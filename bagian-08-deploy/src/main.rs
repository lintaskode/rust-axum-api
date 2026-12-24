use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use catat_api::Konfig;
use sqlx::postgres::PgPoolOptions;
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `catat-api healthcheck`: supaya image tidak perlu memasang curl.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        std::process::exit(if healthcheck() { 0 } else { 1 });
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .with_ansi(false)
        .init();

    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&url)
        .await?;
    sqlx::migrate!().run(&pool).await?;

    let alamat = std::env::var("ALAMAT").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let app = catat_api::app(pool.clone(), &Konfig::dari_env());
    let listener = tokio::net::TcpListener::bind(&alamat).await?;
    tracing::info!(%alamat, "server siap");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(sinyal_berhenti())
    .await?;

    pool.close().await;
    tracing::info!("berhenti dengan rapi");
    Ok(())
}

/// Selesai saat menerima Ctrl+C atau SIGTERM (yang dikirim `docker stop`).
async fn sinyal_berhenti() {
    let mut term = signal(SignalKind::terminate()).expect("pasang SIGTERM");
    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
    tracing::info!("sinyal berhenti diterima, menyelesaikan request yang tersisa");
}

fn healthcheck() -> bool {
    let cek = || -> std::io::Result<bool> {
        let alamat = SocketAddr::from(([127, 0, 0, 1], 3000));
        let batas = Duration::from_secs(3);
        let mut soket = TcpStream::connect_timeout(&alamat, batas)?;
        soket.set_read_timeout(Some(batas))?;
        soket.write_all(b"GET /health HTTP/1.1\r\nHost: lokal\r\nConnection: close\r\n\r\n")?;
        let mut balasan = String::new();
        soket.read_to_string(&mut balasan)?;
        Ok(balasan.starts_with("HTTP/1.1 200"))
    };
    cek().unwrap_or(false)
}
