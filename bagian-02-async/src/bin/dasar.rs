use std::time::{Duration, Instant};

use tokio::time::{sleep, timeout};

async fn ambil(nama: &str, ms: u64) -> String {
    println!("  mulai {nama}");
    sleep(Duration::from_millis(ms)).await;
    println!("  selesai {nama}");
    nama.to_uppercase()
}

#[tokio::main]
async fn main() {
    println!("1. future itu malas");
    let nanti = ambil("kopi", 100);
    println!("  future sudah dibuat, belum ada yang jalan");
    nanti.await;

    println!("2. berurutan");
    let t = Instant::now();
    ambil("profil", 300).await;
    ambil("pesanan", 300).await;
    println!("  total {} ms", t.elapsed().as_millis());

    println!("3. bersamaan dengan join!");
    let t = Instant::now();
    let (a, b) = tokio::join!(ambil("profil", 300), ambil("pesanan", 300));
    println!("  {a} + {b}, total {} ms", t.elapsed().as_millis());

    println!("4. task terpisah dengan spawn");
    let tugas = tokio::spawn(ambil("laporan", 200));
    sleep(Duration::from_millis(50)).await;
    println!("  main mengerjakan hal lain");
    let hasil = tugas.await.expect("tugas panik");
    println!("  hasil: {hasil}");

    println!("5. batas waktu");
    match timeout(Duration::from_millis(100), ambil("layanan lambat", 1000)).await {
        Ok(v) => println!("  dapat {v}"),
        Err(_) => println!("  kelamaan, future-nya dibatalkan"),
    }
    sleep(Duration::from_millis(1200)).await;
    println!("  'selesai layanan lambat' tidak pernah tercetak");
}
