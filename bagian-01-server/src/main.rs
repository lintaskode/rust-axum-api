use std::sync::{Arc, RwLock};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
struct Pengeluaran {
    id: u64,
    kategori: String,
    jumlah: u64,
    keterangan: String,
}

#[derive(Deserialize)]
struct PengeluaranBaru {
    kategori: String,
    jumlah: u64,
    keterangan: String,
}

#[derive(Deserialize)]
struct Saringan {
    kategori: Option<String>,
}

/// Data bersama. `Arc` supaya murah disalin, `RwLock` supaya aman diubah.
type Gudang = Arc<RwLock<Vec<Pengeluaran>>>;

#[tokio::main]
async fn main() {
    let gudang = Gudang::default();

    let app = Router::new()
        .route("/", get(halo))
        .route("/pengeluaran", get(daftar).post(tambah))
        .route("/pengeluaran/{id}", get(ambil))
        .with_state(gudang);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("port 3000 sedang dipakai?");
    println!("server jalan di http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server berhenti");
}

async fn halo() -> &'static str {
    "Halo dari Axum!"
}

async fn daftar(
    State(gudang): State<Gudang>,
    Query(saringan): Query<Saringan>,
) -> Json<Vec<Pengeluaran>> {
    let data = gudang.read().expect("lock rusak");
    let hasil = data
        .iter()
        .filter(|p| saringan.kategori.as_ref().is_none_or(|k| &p.kategori == k))
        .cloned()
        .collect();
    Json(hasil)
}

async fn tambah(
    State(gudang): State<Gudang>,
    Json(baru): Json<PengeluaranBaru>,
) -> (StatusCode, Json<Pengeluaran>) {
    let mut data = gudang.write().expect("lock rusak");
    let item = Pengeluaran {
        id: data.len() as u64 + 1,
        kategori: baru.kategori,
        jumlah: baru.jumlah,
        keterangan: baru.keterangan,
    };
    data.push(item.clone());
    (StatusCode::CREATED, Json(item))
}

async fn ambil(
    State(gudang): State<Gudang>,
    Path(id): Path<u64>,
) -> Result<Json<Pengeluaran>, StatusCode> {
    let data = gudang.read().expect("lock rusak");
    data.iter()
        .find(|p| p.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
