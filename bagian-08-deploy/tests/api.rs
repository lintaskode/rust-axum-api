//! Tes dari luar: kirim request ke router, periksa balasannya.
//! `#[sqlx::test]` memberi tiap tes database baru yang sudah dimigrasi.

use std::net::SocketAddr;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use catat_api::{Konfig, app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "kopi susu gula aren 2026";

/// App dengan jatah longgar, supaya tes lain tidak kena pembatas.
fn app_uji(pool: PgPool) -> Router {
    let konfig = Konfig {
        jatah_beruntun: 100,
        ..Konfig::default()
    };
    app(pool, &konfig)
}

fn request(method: Method, path: &str, token: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        // Server sungguhan mengisi ini sendiri; di tes kita yang isi.
        .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    if let Some(token) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    match body {
        Some(json) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("request")
}

async fn kirim(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.expect("router tidak gagal")
}

async fn isi_json(res: Response) -> Value {
    let bytes = res.into_body().collect().await.expect("body").to_bytes();
    serde_json::from_slice(&bytes).expect("JSON")
}

async fn daftar_lalu_login(app: &Router, username: &str) -> String {
    let kredensial = json!({ "username": username, "password": PASSWORD });
    let res = kirim(
        app,
        request(Method::POST, "/register", None, Some(kredensial.clone())),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let res = kirim(app, request(Method::POST, "/login", None, Some(kredensial))).await;
    assert_eq!(res.status(), StatusCode::OK);
    isi_json(res).await["token"]
        .as_str()
        .expect("token")
        .to_owned()
}

fn catatan() -> Value {
    json!({ "kategori": "makan", "jumlah": 15000, "keterangan": "nasi uduk" })
}

#[sqlx::test]
async fn tanpa_token_ditolak(pool: PgPool) {
    let app = app_uji(pool);
    let res = kirim(&app, request(Method::GET, "/pengeluaran", None, None)).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(res.headers()[header::WWW_AUTHENTICATE], "Bearer");
}

#[sqlx::test]
async fn catatan_tersimpan_dan_muncul_di_daftar(pool: PgPool) {
    let app = app_uji(pool);
    let token = daftar_lalu_login(&app, "sari").await;

    let res = kirim(
        &app,
        request(Method::POST, "/pengeluaran", Some(&token), Some(catatan())),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let res = kirim(
        &app,
        request(Method::GET, "/pengeluaran", Some(&token), None),
    )
    .await;
    let daftar = isi_json(res).await;
    assert_eq!(daftar.as_array().expect("array").len(), 1);
    assert_eq!(daftar[0]["jumlah"], 15000);
}

#[sqlx::test]
async fn data_orang_lain_tidak_terlihat(pool: PgPool) {
    let app = app_uji(pool);
    let sari = daftar_lalu_login(&app, "sari").await;
    let budi = daftar_lalu_login(&app, "budi").await;

    let res = kirim(
        &app,
        request(Method::POST, "/pengeluaran", Some(&sari), Some(catatan())),
    )
    .await;
    let id = isi_json(res).await["id"].as_i64().expect("id");

    let res = kirim(
        &app,
        request(Method::GET, "/pengeluaran", Some(&budi), None),
    )
    .await;
    assert_eq!(isi_json(res).await, json!([]), "Budi melihat data Sari");

    let path = format!("/pengeluaran/{id}");
    let res = kirim(&app, request(Method::DELETE, &path, Some(&budi), None)).await;
    assert_eq!(
        res.status(),
        StatusCode::NOT_FOUND,
        "Budi menghapus data Sari"
    );
}

#[sqlx::test]
async fn login_gagal_jawabannya_seragam(pool: PgPool) {
    let app = app_uji(pool);
    daftar_lalu_login(&app, "sari").await;

    let mut jawaban = Vec::new();
    for username in ["sari", "tidak_ada"] {
        let body = json!({ "username": username, "password": "password yang salah total" });
        let res = kirim(&app, request(Method::POST, "/login", None, Some(body))).await;
        jawaban.push((res.status(), isi_json(res).await));
    }

    assert_eq!(jawaban[0].0, StatusCode::UNAUTHORIZED);
    assert_eq!(jawaban[0], jawaban[1]);
}

#[sqlx::test]
async fn jumlah_nol_ditolak(pool: PgPool) {
    let app = app_uji(pool);
    let token = daftar_lalu_login(&app, "sari").await;
    let body = json!({ "kategori": "makan", "jumlah": 0, "keterangan": "" });

    let res = kirim(
        &app,
        request(Method::POST, "/pengeluaran", Some(&token), Some(body)),
    )
    .await;

    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(isi_json(res).await["error"]["kode"], "validasi");
}

#[sqlx::test]
async fn sesi_kedaluwarsa_ditolak(pool: PgPool) {
    let app = app_uji(pool.clone());
    let token = daftar_lalu_login(&app, "sari").await;

    // Daripada menunggu 8 jam, mundurkan waktunya di database.
    sqlx::query("UPDATE sesi SET kedaluwarsa = now() - interval '1 second'")
        .execute(&pool)
        .await
        .expect("update");

    let res = kirim(
        &app,
        request(Method::GET, "/pengeluaran", Some(&token), None),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn login_beruntun_dibatasi(pool: PgPool) {
    let konfig = Konfig {
        jatah_beruntun: 2,
        detik_per_jatah: 60,
        ..Konfig::default()
    };
    let app = app(pool, &konfig);
    let body = json!({ "username": "sari", "password": PASSWORD });

    let mut status = Vec::new();
    for _ in 0..3 {
        let res = kirim(
            &app,
            request(Method::POST, "/login", None, Some(body.clone())),
        )
        .await;
        status.push(res.status().as_u16());
    }

    assert_eq!(status, [401, 401, 429]);
}
