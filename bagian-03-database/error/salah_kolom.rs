// Nama kolom sengaja salah: `jumla`.
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = sqlx::PgPool::connect("").await?;
    sqlx::query!("SELECT id, jumla FROM pengeluaran")
        .fetch_all(&pool)
        .await?;
    Ok(())
}
