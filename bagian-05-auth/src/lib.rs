mod auth;
mod error;
mod extract;
mod pengeluaran;

use std::sync::Arc;

use axum::{
    Router,
    extract::FromRef,
    routing::{delete, get, post},
};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use error::AppError;

/// Paling banyak sekian hashing password berjalan bersamaan.
/// Tiap hashing Argon2id di sini memakai sekitar 19 MiB memori.
const SLOT_HASH: usize = 4;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    slot_hash: Arc<Semaphore>,
}

impl FromRef<AppState> for PgPool {
    fn from_ref(state: &AppState) -> Self {
        state.pool.clone()
    }
}

pub fn app(pool: PgPool) -> Router {
    let state = AppState {
        pool,
        slot_hash: Arc::new(Semaphore::new(SLOT_HASH)),
    };

    Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/logout", post(auth::logout))
        .route(
            "/pengeluaran",
            get(pengeluaran::daftar).post(pengeluaran::tambah),
        )
        .route("/pengeluaran/{id}", delete(pengeluaran::hapus))
        .fallback(async || AppError::TidakDitemukan)
        .with_state(state)
}
