<div align="center">

# Membangun REST API dengan Rust (Axum)

### Runnable code for the Lintaskode Axum series (written in Indonesian)

[![Read the series](https://img.shields.io/badge/Read_the_series-lintaskode.id-0369a1?style=for-the-badge)](https://lintaskode.id/blog/series/membangun-rest-api-dengan-rust-axum)

![Rust](https://img.shields.io/badge/Rust-1.100-b7410e?style=flat-square)
![Axum](https://img.shields.io/badge/Axum-0.8-555?style=flat-square)
![SQLx](https://img.shields.io/badge/SQLx-0.9-555?style=flat-square)
![PostgreSQL](https://img.shields.io/badge/PostgreSQL-18-336791?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)

[Features](#-features) · [Architecture](#-architecture) · [Running locally](#-running-locally) · [Production](#-production) · [Security](#-security)

</div>

## ✨ Features

One crate per article. Each folder holds the whole app as it stands after that lesson, so you can start anywhere.

| Lesson | Folder | Package | Article |
|---|---|---|---|
| 1. Routing, handlers, extractors | `bagian-01-server` | `server` | [Baca](https://lintaskode.id/blog/server-pertama-dengan-axum-dan-tokio) |
| 2. Async: futures, tasks, blocking | `bagian-02-async` | `asinkron` | [Baca](https://lintaskode.id/blog/async-rust-future-task-dan-server-yang-macet) |
| 3. PostgreSQL with SQLx | `bagian-03-database` | `database` | [Baca](https://lintaskode.id/blog/postgresql-dengan-sqlx-migrasi-dan-query-yang-dicek-compiler) |
| 4. Error handling | `bagian-04-error` | `penanganan-error` | [Baca](https://lintaskode.id/blog/error-handling-axum-dari-result-ke-response-http) |
| 5. Passwords, sessions, JWT | `bagian-05-auth` | `auth` | [Baca](https://lintaskode.id/blog/autentikasi-rust-argon2-sesi-dan-jwt) |
| 6. Logging, rate limiting, CORS | `bagian-06-middleware` | `middleware` | [Baca](https://lintaskode.id/blog/middleware-axum-logging-rate-limit-dan-cors) |
| 7. Integration tests | `bagian-07-testing` | `uji` | [Baca](https://lintaskode.id/blog/integration-test-rest-api-rust-dengan-postgresql) |
| 8. Docker and deployment | `bagian-08-deploy` | `catat-api` | [Baca](https://lintaskode.id/blog/deploy-api-rust-dengan-docker-multi-stage) |

Where an article shows a compiler error, the broken file is in that lesson's `error/` folder.

## 🧭 Architecture

```mermaid
flowchart LR
    C[Client] -->|HTTPS| P[Reverse proxy]
    P --> M[Middleware]
    M --> H[Axum handlers]
    H -->|SQLx| D[(PostgreSQL)]
```

| Part | Location |
|---|---|
| Cargo workspace and versions | `Cargo.toml`, `Cargo.lock` |
| Lessons | `bagian-*/` |
| Offline query cache | `bagian-*/.sqlx/` |
| Local database | `compose.yaml` |
| Docker image and server files | `bagian-08-deploy/` |
| Verification script | `scripts/check.sh` |

## 💻 Running locally

Requirements: Git, a stable Rust toolchain 1.94 or newer, and Docker with Compose. The code was verified with Rust 1.100.1 on Linux (in Docker). Lesson 8 uses Unix signals, so on Windows run it in Docker or WSL.

1. Clone the repository.

   ```bash
   git clone https://github.com/lintaskode/rust-axum-api.git
   cd rust-axum-api
   ```

2. Start PostgreSQL (needed from lesson 3).

   ```bash
   docker compose up -d
   ```

3. Run a lesson from its folder. Lessons 3 and 4 use the database `catat_dasar`; lessons 5 to 8 use `catat`.

   ```bash
   cd bagian-05-auth
   export DATABASE_URL=postgres://catat:catat-lokal@localhost:5432/catat
   cargo run
   ```

The server listens on `http://127.0.0.1:3000`. The build checks SQL against `DATABASE_URL` if it is set. Set `SQLX_OFFLINE=true` to use the committed `.sqlx` cache instead.

## 🚀 Production

This is teaching code and is not hosted anywhere. `bagian-08-deploy/` contains a multi-stage `Dockerfile`, a Compose file, and a Caddyfile example. The image was built and run locally. The steps on a real VPS with a public domain have not been executed.

## 🛠️ Commands

| Command | What it does |
|---|---|
| `cargo run -p server` | Lesson 1 |
| `cargo run -p asinkron --bin dasar` | Lesson 2, async basics |
| `cargo run -p asinkron --bin asinkron` | Lesson 2, blocking demonstration |
| `cargo run -p auth --example jwt` | Lesson 5, JWT comparison |
| `cargo test -p uji` | Lesson 7 tests (needs the database) |
| `bash scripts/check.sh` | Format, lint, test, and check that the broken examples still fail (needs `clippy`, `rustfmt`, and `sqlx-cli` 0.9) |

## 🔒 Security

The passwords in `compose.yaml` and `.env.example` files are local placeholders. Never use them on a server. Do not commit a real `.env` file or a database dump.

<div align="center">
<br>
<sub>© Lintaskode · <a href="https://lintaskode.id">lintaskode.id</a> · MIT License</sub>
</div>
