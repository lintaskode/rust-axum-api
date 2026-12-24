//! Server kecil plus "klien" di program yang sama, untuk melihat akibat
//! memblokir thread milik runtime.

use std::time::{Duration, Instant};

use axum::{Router, routing::get};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinSet,
};

const KERJA: Duration = Duration::from_millis(500);

// SALAH: `std::thread::sleep` menahan thread. Ganti dengan pekerjaan
// sinkron apa pun yang lama, akibatnya sama.
async fn blokir() -> &'static str {
    std::thread::sleep(KERJA);
    "selesai"
}

// BENAR: `.await` melepas thread selama menunggu.
async fn tunggu() -> &'static str {
    tokio::time::sleep(KERJA).await;
    "selesai"
}

// BENAR: pekerjaan sinkron dipindah ke thread pool khusus.
async fn pindahkan() -> &'static str {
    tokio::task::spawn_blocking(|| std::thread::sleep(KERJA))
        .await
        .expect("tugas panik");
    "selesai"
}

async fn cek() -> &'static str {
    "ok"
}

// Dua worker saja, supaya efeknya gampang terlihat di komputer mana pun.
#[tokio::main(worker_threads = 2)]
async fn main() {
    let app = Router::new()
        .route("/blokir", get(blokir))
        .route("/tunggu", get(tunggu))
        .route("/pindahkan", get(pindahkan))
        .route("/cek", get(cek));

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let alamat = listener.local_addr().expect("alamat");
    tokio::spawn(async move { axum::serve(listener, app).await });

    for path in ["/blokir", "/tunggu", "/pindahkan"] {
        uji(alamat, path).await;
    }
}

/// Kirim 8 request sekaligus, lalu satu request ringan ke /cek.
/// Klien jalan di runtime sendiri supaya tidak ikut macet.
async fn uji(alamat: std::net::SocketAddr, path: &'static str) {
    let klien = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("runtime klien");
        rt.block_on(async {
            let mulai = Instant::now();
            let mut set = JoinSet::new();
            for _ in 0..8 {
                set.spawn(minta(alamat, path));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;

            let t = Instant::now();
            minta(alamat, "/cek").await;
            let cek = t.elapsed();

            set.join_all().await;
            (mulai.elapsed(), cek)
        })
    });

    // Menunggu thread klien tanpa memblokir runtime server.
    let (total, cek) = tokio::task::spawn_blocking(move || klien.join().expect("klien"))
        .await
        .expect("join");
    println!(
        "{path:<11} 8 request selesai dalam {:>4} ms, /cek dijawab dalam {:>4} ms",
        total.as_millis(),
        cek.as_millis()
    );
}

async fn minta(alamat: std::net::SocketAddr, path: &str) {
    let mut soket = TcpStream::connect(alamat).await.expect("connect");
    let req = format!("GET {path} HTTP/1.1\r\nHost: lokal\r\nConnection: close\r\n\r\n");
    soket.write_all(req.as_bytes()).await.expect("kirim");
    let mut balasan = String::new();
    soket.read_to_string(&mut balasan).await.expect("baca");
    assert!(balasan.starts_with("HTTP/1.1 200"), "{balasan}");
}
