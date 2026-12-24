<div align="center">

# Membangun REST API dengan Rust (Axum)

### Kode yang bisa langsung dijalankan untuk seri Axum di Lintaskode

[![Baca serinya](https://img.shields.io/badge/Baca_serinya-lintaskode.id-0369a1?style=for-the-badge)](https://lintaskode.id/blog/series/membangun-rest-api-dengan-rust-axum)

![Rust](https://img.shields.io/badge/Rust-1.100-b7410e?style=flat-square)
![Axum](https://img.shields.io/badge/Axum-0.8-555?style=flat-square)
![SQLx](https://img.shields.io/badge/SQLx-0.9-555?style=flat-square)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-18-336791?style=flat-square)
![Lisensi](https://img.shields.io/badge/lisensi-MIT-green?style=flat-square)

[Daftar pelajaran](#-daftar-pelajaran) · [Arsitektur](#-arsitektur) · [Menjalankan di komputer](#-menjalankan-di-komputer) · [Server produksi](#-server-produksi) · [Keamanan](#-keamanan)

</div>

## ✨ Daftar pelajaran

Satu artikel, satu *crate*. Setiap folder berisi aplikasi utuh sampai pelajaran tersebut, jadi kamu bisa mulai dari mana saja.

| Pelajaran | Folder | Package | Artikel |
|---|---|---|---|
| 1. Server pertama dengan Axum dan Tokio | `bagian-01-server` | `server` | [Baca](https://lintaskode.id/blog/server-pertama-dengan-axum-dan-tokio) |
| 2. Async di Rust, dan kenapa server bisa macet | `bagian-02-async` | `asinkron` | [Baca](https://lintaskode.id/blog/async-rust-future-task-dan-server-yang-macet) |
| 3. PostgreSQL dengan SQLx, query dicek compiler | `bagian-03-database` | `database` | [Baca](https://lintaskode.id/blog/postgresql-dengan-sqlx-migrasi-dan-query-yang-dicek-compiler) |
| 4. Error handling: dari Result ke response HTTP | `bagian-04-error` | `penanganan-error` | [Baca](https://lintaskode.id/blog/error-handling-axum-dari-result-ke-response-http) |
| 5. Autentikasi: Argon2, sesi, dan JWT | `bagian-05-auth` | `auth` | [Baca](https://lintaskode.id/blog/autentikasi-rust-argon2-sesi-dan-jwt) |
| 6. Middleware: logging, rate limit, dan CORS | `bagian-06-middleware` | `middleware` | [Baca](https://lintaskode.id/blog/middleware-axum-logging-rate-limit-dan-cors) |
| 7. Integration test dengan PostgreSQL sungguhan | `bagian-07-testing` | `uji` | [Baca](https://lintaskode.id/blog/integration-test-rest-api-rust-dengan-postgresql) |
| 8. Docker multi-stage dan deploy ke VPS | `bagian-08-deploy` | `catat-api` | [Baca](https://lintaskode.id/blog/deploy-api-rust-dengan-docker-multi-stage) |

Kalau sebuah artikel menampilkan error compiler, berkas rusaknya ada di folder `error/` pelajaran itu.

## 🧭 Arsitektur

```mermaid
flowchart LR
    C[Klien] -->|HTTPS| P[Reverse proxy]
    P --> M[Middleware]
    M --> H[Handler Axum]
    H -->|SQLx| D[(PostgreSQL)]
```

| Bagian | Lokasi |
|---|---|
| Workspace Cargo dan versi dependensi | `Cargo.toml`, `Cargo.lock` |
| Pelajaran | `bagian-*/` |
| Cache query untuk mode offline | `bagian-*/.sqlx/` |
| Database lokal | `compose.yaml` |
| Image Docker dan berkas server | `bagian-08-deploy/` |
| Skrip pemeriksaan | `scripts/check.sh` |

## 💻 Menjalankan di komputer

Yang dibutuhkan: Git, toolchain Rust stable versi 1.94 atau lebih baru, dan Docker dengan Compose. Kode sudah diperiksa dengan Rust 1.100.1 di Linux (di dalam Docker). Pelajaran 8 memakai sinyal Unix, jadi di Windows jalankan lewat Docker atau WSL.

1. Clone repositori.

   ```bash
   git clone https://github.com/lintaskode/rust-axum-api.git
   cd rust-axum-api
   ```

2. Jalankan PostgreSQL (dibutuhkan mulai pelajaran 3).

   ```bash
   docker compose up -d
   ```

3. Jalankan pelajaran dari foldernya. Pelajaran 3 dan 4 memakai database `catat_dasar`, sedangkan pelajaran 5 sampai 8 memakai `catat`.

   ```bash
   cd bagian-05-auth
   export DATABASE_URL=postgres://catat:catat-lokal@localhost:5432/catat
   cargo run
   ```

Server bisa diakses di `http://127.0.0.1:3000`. Saat build, SQL diperiksa ke `DATABASE_URL` kalau variabel itu diisi. Isi `SQLX_OFFLINE=true` untuk memakai cache `.sqlx` yang sudah ada di repositori.

## 🚀 Server produksi

Ini kode untuk belajar dan tidak di-hosting di mana pun. Folder `bagian-08-deploy/` berisi `Dockerfile` multi-stage, berkas Compose, dan contoh Caddyfile. Image-nya sudah di-build dan dijalankan di komputer lokal. Langkah di VPS sungguhan dengan domain publik belum pernah dijalankan.

## 🛠️ Perintah

| Perintah | Kegunaan |
|---|---|
| `cargo run -p server` | Pelajaran 1 |
| `cargo run -p asinkron --bin dasar` | Pelajaran 2, dasar-dasar async |
| `cargo run -p asinkron --bin asinkron` | Pelajaran 2, demonstrasi blocking |
| `cargo run -p auth --example jwt` | Pelajaran 5, perbandingan JWT |
| `cargo test -p uji` | Tes pelajaran 7 (butuh database) |
| `bash scripts/check.sh` | Cek format, lint, tes, dan memastikan contoh rusak tetap gagal (butuh `clippy`, `rustfmt`, dan `sqlx-cli` 0.9) |

## 🔒 Keamanan

Password di `compose.yaml` dan berkas `.env.example` hanya contoh untuk lokal. Jangan pernah dipakai di server. Jangan commit berkas `.env` asli atau dump database.

<div align="center">
<br>
<sub>© Lintaskode · <a href="https://lintaskode.id">lintaskode.id</a> · Lisensi MIT</sub>
</div>
