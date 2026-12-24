// Kolom `jumlah` bertipe BIGINT, tapi diisi teks.
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = sqlx::PgPool::connect("").await?;
    sqlx::query!("UPDATE pengeluaran SET jumlah = $1", "lima ribu")
        .execute(&pool)
        .await?;
    Ok(())
}
