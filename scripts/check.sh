#!/usr/bin/env bash
# Memeriksa semua bagian: format, lint, tes, dan contoh yang sengaja rusak.
# Butuh PostgreSQL (lihat compose.yaml), sqlx-cli, clippy, dan rustfmt.
set -euo pipefail
cd "$(dirname "$0")/.."

SERVER=${SERVER_DB:-postgres://catat:catat-lokal@localhost:5432}
export DATABASE_URL=$SERVER/catat

cargo fmt --check

# Build, lint, dan tes memakai folder .sqlx, sama seperti di CI.
SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings
SQLX_OFFLINE=true cargo test --workspace

# Cache .sqlx harus cocok dengan skema di migrations/.
for b in 03-database 04-error 05-auth 06-middleware 07-testing 08-deploy; do
    case $b in 03-* | 04-*) db=catat_dasar ;; *) db=catat ;; esac
    (
        cd "bagian-$b"
        export DATABASE_URL=$SERVER/$db
        sqlx migrate run
        cargo sqlx prepare --check
    )
done

# Contoh rusak: harus GAGAL dikompilasi dengan pesan yang diharapkan.
expect_compile_error() {
    local dir=$1 pkg=$2 name=$3 pattern=$4 db=${5:-catat} log
    mkdir -p "$dir/examples"
    cp "$dir/error/$name.rs" "$dir/examples/_rusak.rs"
    if log=$(DATABASE_URL=$SERVER/$db cargo build -p "$pkg" --example _rusak 2>&1); then
        rm "$dir/examples/_rusak.rs"
        echo "FAIL: $dir/error/$name.rs compiled but should not"
        exit 1
    fi
    rm "$dir/examples/_rusak.rs"
    rmdir "$dir/examples" 2>/dev/null || true
    grep -qF "$pattern" <<<"$log" || { echo "FAIL: $name: missing '$pattern'"; echo "$log"; exit 1; }
    echo "ok (compile error)  $dir/error/$name.rs"
}

expect_compile_error bagian-01-server server urutan_extractor 'must be the last argument'
expect_compile_error bagian-02-async asinkron lock_lintas_await 'cannot be sent between threads safely'
expect_compile_error bagian-03-database database salah_kolom 'column "jumla" does not exist' catat_dasar
expect_compile_error bagian-03-database database salah_tipe 'mismatched types' catat_dasar

echo "All checks passed."
