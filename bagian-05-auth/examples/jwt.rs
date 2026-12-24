//! Pembanding untuk sesi: JWT. Server tidak menyimpan apa-apa, cukup
//! memeriksa tanda tangan.

use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Klaim {
    sub: String,
    exp: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Contoh saja. Di server sungguhan: minimal 32 byte acak, dari environment.
    let rahasia = b"rahasia-contoh-hanya-untuk-latihan-lokal";

    let klaim = Klaim {
        sub: "sari".into(),
        exp: get_current_timestamp() + 15 * 60,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &klaim,
        &EncodingKey::from_secret(rahasia)?,
    )?;
    println!("token:\n{token}\n");

    let kunci = DecodingKey::from_secret(rahasia)?;
    // Algoritma ditentukan server, bukan dibaca dari token.
    let aturan = Validation::new(Algorithm::HS256);

    let isi = decode::<Klaim>(&token, &kunci, &aturan)?;
    println!("asli        -> sub = {}", isi.claims.sub);

    // Isi diubah tanpa tahu rahasianya.
    let potong: Vec<&str> = token.split('.').collect();
    let lain = encode(
        &Header::new(Algorithm::HS256),
        &Klaim {
            sub: "admin".into(),
            exp: klaim.exp,
        },
        &EncodingKey::from_secret(b"rahasia-tebakan-penyerang-yang-salah-sekali")?,
    )?;
    let oplosan = format!(
        "{}.{}.{}",
        potong[0],
        lain.split('.').nth(1).unwrap_or_default(),
        potong[2]
    );
    match decode::<Klaim>(&oplosan, &kunci, &aturan) {
        Ok(_) => println!("diubah      -> DITERIMA (bahaya)"),
        Err(e) => println!("diubah      -> ditolak: {e}"),
    }

    let basi = encode(
        &Header::new(Algorithm::HS256),
        &Klaim {
            sub: "sari".into(),
            exp: get_current_timestamp() - 3600,
        },
        &EncodingKey::from_secret(rahasia)?,
    )?;
    match decode::<Klaim>(&basi, &kunci, &aturan) {
        Ok(_) => println!("kedaluwarsa -> DITERIMA (bahaya)"),
        Err(e) => println!("kedaluwarsa -> ditolak: {e}"),
    }
    Ok(())
}
