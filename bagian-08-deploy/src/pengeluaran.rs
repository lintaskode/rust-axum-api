use axum::{extract::State, http::StatusCode};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    auth::Pengguna,
    error::AppError,
    extract::{JsonApi, PathApi, QueryApi},
};

#[derive(Serialize)]
pub struct Pengeluaran {
    id: i64,
    kategori: String,
    jumlah: i64,
    keterangan: String,
    dibuat: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct PengeluaranBaru {
    kategori: String,
    jumlah: i64,
    keterangan: String,
}

impl PengeluaranBaru {
    fn periksa(&self) -> Result<(), AppError> {
        if self.kategori.trim().is_empty() || self.kategori.chars().count() > 50 {
            return Err(AppError::Validasi("kategori wajib 1 sampai 50 karakter"));
        }
        if self.jumlah <= 0 {
            return Err(AppError::Validasi("jumlah harus lebih dari 0"));
        }
        if self.keterangan.chars().count() > 200 {
            return Err(AppError::Validasi("keterangan maksimal 200 karakter"));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct Saringan {
    kategori: Option<String>,
}

pub async fn daftar(
    pengguna: Pengguna,
    State(pool): State<PgPool>,
    QueryApi(saringan): QueryApi<Saringan>,
) -> Result<JsonApi<Vec<Pengeluaran>>, AppError> {
    let data = sqlx::query_as!(
        Pengeluaran,
        r#"SELECT id, kategori, jumlah, keterangan, dibuat
           FROM pengeluaran
           WHERE pengguna_id = $1 AND ($2::text IS NULL OR kategori = $2)
           ORDER BY id DESC
           LIMIT 100"#,
        pengguna.id,
        saringan.kategori
    )
    .fetch_all(&pool)
    .await?;
    Ok(JsonApi(data))
}

pub async fn tambah(
    pengguna: Pengguna,
    State(pool): State<PgPool>,
    JsonApi(baru): JsonApi<PengeluaranBaru>,
) -> Result<(StatusCode, JsonApi<Pengeluaran>), AppError> {
    baru.periksa()?;

    let item = sqlx::query_as!(
        Pengeluaran,
        r#"INSERT INTO pengeluaran (pengguna_id, kategori, jumlah, keterangan)
           VALUES ($1, $2, $3, $4)
           RETURNING id, kategori, jumlah, keterangan, dibuat"#,
        pengguna.id,
        baru.kategori.trim(),
        baru.jumlah,
        baru.keterangan
    )
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, JsonApi(item)))
}

pub async fn hapus(
    pengguna: Pengguna,
    State(pool): State<PgPool>,
    PathApi(id): PathApi<i64>,
) -> Result<StatusCode, AppError> {
    // Syarat pemilik ada di query-nya. Milik orang lain = "tidak ditemukan".
    let hasil = sqlx::query!(
        "DELETE FROM pengeluaran WHERE id = $1 AND pengguna_id = $2",
        id,
        pengguna.id
    )
    .execute(&pool)
    .await?;

    if hasil.rows_affected() == 0 {
        return Err(AppError::TidakDitemukan);
    }
    Ok(StatusCode::NO_CONTENT)
}
