use std::net::SocketAddr;

use middleware::Konfig;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    sqlx::migrate!().run(&pool).await?;

    let app = middleware::app(pool, &Konfig::dari_env());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("server jalan di http://127.0.0.1:3000");
    // `with_connect_info` supaya alamat IP klien bisa dibaca pembatas.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
