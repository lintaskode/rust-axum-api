use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    extract::{FromRequestParts, State},
    http::{StatusCode, header, request::Parts},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{AppState, error::AppError, extract::JsonApi};

// Sengaja tidak `#[derive(Debug)]`, supaya password tidak bisa ikut tercetak ke log.
#[derive(Deserialize)]
pub struct Kredensial {
    username: String,
    password: String,
}

#[derive(Serialize)]
pub struct Token {
    token: String,
}

/// Hash asal-asalan untuk username yang tidak ada, supaya login tetap
/// mengerjakan Argon2 dan lama jawabannya tidak membocorkan apa-apa.
static HASH_PALSU: LazyLock<String> =
    LazyLock::new(|| hash_password("hanya-pengisi-waktu").expect("argon2"));

/// `Argon2::default()` = Argon2id, m = 19456 KiB, t = 2, p = 1.
fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn cocok(password: &str, tersimpan: &str) -> bool {
    PasswordHash::new(tersimpan).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

/// Jalankan kerja berat di thread pool blocking, dibatasi jumlahnya.
async fn di_slot_hash<T: Send + 'static>(
    state: &AppState,
    kerja: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    let slot = state
        .slot_hash
        .clone()
        .acquire_owned()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    tokio::task::spawn_blocking(move || {
        // Slot ikut pindah ke sini. Kalau klien memutus koneksi, future di
        // atas dibatalkan, tapi slot baru lepas setelah hashing selesai.
        let _slot = slot;
        kerja()
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn register(
    State(state): State<AppState>,
    JsonApi(k): JsonApi<Kredensial>,
) -> Result<StatusCode, AppError> {
    let username = k.username.trim().to_lowercase();
    if !(3..=32).contains(&username.len())
        || !username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(AppError::Validasi(
            "username 3 sampai 32 karakter: huruf, angka, garis bawah",
        ));
    }
    if !(15..=128).contains(&k.password.chars().count()) {
        return Err(AppError::Validasi("password 15 sampai 128 karakter"));
    }

    let hash = di_slot_hash(&state, move || hash_password(&k.password))
        .await?
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let hasil = sqlx::query!(
        "INSERT INTO pengguna (username, password_hash) VALUES ($1, $2)
         ON CONFLICT (username) DO NOTHING",
        username,
        hash
    )
    .execute(&state.pool)
    .await?;

    if hasil.rows_affected() == 0 {
        return Err(AppError::SudahAda);
    }
    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(state): State<AppState>,
    JsonApi(k): JsonApi<Kredensial>,
) -> Result<JsonApi<Token>, AppError> {
    // Batas yang sama dengan register: jangan hash input raksasa.
    if k.password.chars().count() > 128 {
        return Err(AppError::BelumMasuk);
    }

    let username = k.username.trim().to_lowercase();
    let pengguna = sqlx::query!(
        "SELECT id, password_hash FROM pengguna WHERE username = $1",
        username
    )
    .fetch_optional(&state.pool)
    .await?;

    let (id, hash) = match pengguna {
        Some(p) => (Some(p.id), Some(p.password_hash)),
        None => (None, None),
    };
    let benar = di_slot_hash(&state, move || {
        cocok(&k.password, hash.as_deref().unwrap_or(&HASH_PALSU))
    })
    .await?;

    let Some(id) = id.filter(|_| benar) else {
        return Err(AppError::BelumMasuk);
    };

    Ok(JsonApi(Token {
        token: buat_sesi(&state.pool, id).await?,
    }))
}

/// 32 byte acak dari sistem operasi (256 bit).
fn token_baru() -> Result<String, AppError> {
    let mut acak = [0u8; 32];
    getrandom::fill(&mut acak).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(acak.iter().map(|b| format!("{b:02x}")).collect())
}

fn sidik(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

async fn buat_sesi(pool: &PgPool, pengguna_id: i64) -> Result<String, AppError> {
    let token = token_baru()?;

    sqlx::query!(
        "DELETE FROM sesi WHERE pengguna_id = $1 AND kedaluwarsa <= now()",
        pengguna_id
    )
    .execute(pool)
    .await?;

    // Batas mutlak 8 jam. Yang disimpan sidiknya, bukan tokennya.
    sqlx::query!(
        "INSERT INTO sesi (token_hash, pengguna_id, kedaluwarsa)
         VALUES ($1, $2, now() + interval '8 hours')",
        sidik(&token),
        pengguna_id
    )
    .execute(pool)
    .await?;

    Ok(token)
}

/// Taruh di parameter handler, dan handler itu otomatis wajib login.
pub struct Pengguna {
    pub id: i64,
    token_hash: Vec<u8>,
}

impl FromRequestParts<AppState> for Pengguna {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::BelumMasuk)?;
        let token_hash = sidik(token);

        // Sekaligus memeriksa batas mutlak, batas diam 30 menit, dan
        // mencatat pemakaian terakhir.
        let sesi = sqlx::query!(
            "UPDATE sesi SET terakhir_dipakai = now()
             WHERE token_hash = $1
               AND kedaluwarsa > now()
               AND terakhir_dipakai > now() - interval '30 minutes'
             RETURNING pengguna_id",
            token_hash
        )
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::BelumMasuk)?;

        Ok(Pengguna {
            id: sesi.pengguna_id,
            token_hash,
        })
    }
}

pub async fn logout(
    State(pool): State<PgPool>,
    pengguna: Pengguna,
) -> Result<StatusCode, AppError> {
    sqlx::query!(
        "DELETE FROM sesi WHERE token_hash = $1",
        pengguna.token_hash
    )
    .execute(&pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
