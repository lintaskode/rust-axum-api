use std::sync::{Arc, Mutex};

use axum::{Router, extract::State, routing::get};

async fn catat() {}

// Guard dari `std::sync::Mutex` masih dipegang saat `.await`.
#[axum::debug_handler]
async fn hitung(State(angka): State<Arc<Mutex<u64>>>) -> String {
    let mut n = angka.lock().unwrap();
    *n += 1;
    catat().await;
    n.to_string()
}

#[tokio::main]
async fn main() {
    let _app: Router = Router::new()
        .route("/", get(hitung))
        .with_state(Arc::new(Mutex::new(0)));
}
