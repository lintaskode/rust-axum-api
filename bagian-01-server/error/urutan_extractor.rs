use axum::{Json, Router, extract::State, routing::post};

// `Json` membaca body request, jadi harus jadi parameter TERAKHIR.
// Di sini sengaja ditaruh di depan.
#[axum::debug_handler]
async fn tambah(Json(nama): Json<String>, State(sapaan): State<String>) -> String {
    format!("{sapaan}, {nama}")
}

#[tokio::main]
async fn main() {
    let _app: Router = Router::new()
        .route("/", post(tambah))
        .with_state(String::from("Halo"));
}
