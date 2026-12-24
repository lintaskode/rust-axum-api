mod auth;
mod error;
mod extract;
mod lapisan;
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
pub use lapisan::Konfig;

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

pub fn app(pool: PgPool, konfig: &Konfig) -> Router {
    let state = AppState {
        pool,
        slot_hash: Arc::new(Semaphore::new(SLOT_HASH)),
    };

    // Hanya dua route ini yang dijatah: tiap panggilannya mahal dan
    // jadi sasaran tebak-password.
    let masuk = Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login));
    let masuk = lapisan::jatah(masuk, konfig);

    let router = Router::new()
        .merge(masuk)
        .route("/logout", post(auth::logout))
        .route(
            "/pengeluaran",
            get(pengeluaran::daftar).post(pengeluaran::tambah),
        )
        .route("/pengeluaran/{id}", delete(pengeluaran::hapus))
        .fallback(async || AppError::TidakDitemukan)
        .with_state(state);

    lapisan::pasang(router, konfig)
}
