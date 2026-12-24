mod error;
mod extract;

use axum::{Router, extract::State, http::StatusCode, routing::get};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};

use error::AppError;
use extract::{JsonApi, PathApi, QueryApi};

#[derive(Serialize)]
struct Pengeluaran {
    id: i64,
    kategori: String,
    jumlah: i64,
    keterangan: String,
    dibuat: DateTime<Utc>,
}

#[derive(Deserialize)]
struct PengeluaranBaru {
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
struct Saringan {
    kategori: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/pengeluaran", get(daftar).post(tambah))
        .route("/pengeluaran/{id}", get(ambil))
        .fallback(async || AppError::TidakDitemukan)
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("server jalan di http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn daftar(
    State(pool): State<PgPool>,
    QueryApi(saringan): QueryApi<Saringan>,
) -> Result<JsonApi<Vec<Pengeluaran>>, AppError> {
    let data = sqlx::query_as!(
        Pengeluaran,
        r#"SELECT id, kategori, jumlah, keterangan, dibuat
           FROM pengeluaran
           WHERE $1::text IS NULL OR kategori = $1
           ORDER BY id DESC
           LIMIT 100"#,
        saringan.kategori
    )
    .fetch_all(&pool)
    .await?;
    Ok(JsonApi(data))
}

async fn tambah(
    State(pool): State<PgPool>,
    JsonApi(baru): JsonApi<PengeluaranBaru>,
) -> Result<(StatusCode, JsonApi<Pengeluaran>), AppError> {
    baru.periksa()?;

    let item = sqlx::query_as!(
        Pengeluaran,
        r#"INSERT INTO pengeluaran (kategori, jumlah, keterangan)
           VALUES ($1, $2, $3)
           RETURNING id, kategori, jumlah, keterangan, dibuat"#,
        baru.kategori.trim(),
        baru.jumlah,
        baru.keterangan
    )
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, JsonApi(item)))
}

async fn ambil(
    State(pool): State<PgPool>,
    PathApi(id): PathApi<i64>,
) -> Result<JsonApi<Pengeluaran>, AppError> {
    let item = sqlx::query_as!(
        Pengeluaran,
        "SELECT id, kategori, jumlah, keterangan, dibuat FROM pengeluaran WHERE id = $1",
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::TidakDitemukan)?;
    Ok(JsonApi(item))
}
