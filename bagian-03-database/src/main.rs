use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};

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

#[derive(Deserialize)]
struct Saringan {
    kategori: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    // Migrasi ikut tertanam di dalam binary.
    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/pengeluaran", get(daftar).post(tambah))
        .route("/pengeluaran/{id}", get(ambil))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("server jalan di http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn daftar(
    State(pool): State<PgPool>,
    Query(saringan): Query<Saringan>,
) -> Result<Json<Vec<Pengeluaran>>, StatusCode> {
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
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(data))
}

async fn tambah(
    State(pool): State<PgPool>,
    Json(baru): Json<PengeluaranBaru>,
) -> Result<(StatusCode, Json<Pengeluaran>), StatusCode> {
    let item = sqlx::query_as!(
        Pengeluaran,
        r#"INSERT INTO pengeluaran (kategori, jumlah, keterangan)
           VALUES ($1, $2, $3)
           RETURNING id, kategori, jumlah, keterangan, dibuat"#,
        baru.kategori,
        baru.jumlah,
        baru.keterangan
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((StatusCode::CREATED, Json(item)))
}

async fn ambil(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Pengeluaran>, StatusCode> {
    sqlx::query_as!(
        Pengeluaran,
        "SELECT id, kategori, jumlah, keterangan, dibuat FROM pengeluaran WHERE id = $1",
        id
    )
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map(Json)
    .ok_or(StatusCode::NOT_FOUND)
}
