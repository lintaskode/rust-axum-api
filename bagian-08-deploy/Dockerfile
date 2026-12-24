# syntax=docker/dockerfile:1
# Jalankan dari akar repo:
#   docker build -f bagian-08-deploy/Dockerfile -t catat-api .

FROM rust:1.100-slim-trixie AS build
WORKDIR /app
COPY . .
# Query diperiksa dari folder .sqlx, tanpa database saat build.
ENV SQLX_OFFLINE=true
# Cache registry dan target disimpan oleh Docker, tidak ikut ke image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p catat-api \
    && cp target/release/catat-api /usr/local/bin/catat-api

FROM debian:trixie-slim
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin app
COPY --from=build /usr/local/bin/catat-api /usr/local/bin/catat-api
USER 10001
ENV ALAMAT=0.0.0.0:3000
EXPOSE 3000
HEALTHCHECK --interval=10s --timeout=5s --retries=3 CMD ["catat-api", "healthcheck"]
ENTRYPOINT ["catat-api"]
