//! Semua middleware dikumpulkan di sini.

use std::{
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::{ConnectInfo, DefaultBodyLimit},
    http::{HeaderName, HeaderValue, Method, Request, StatusCode, header},
    response::{IntoResponse, Response},
};
use tower_governor::{
    GovernorError, GovernorLayer, governor::GovernorConfigBuilder, key_extractor::KeyExtractor,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::error::AppError;

#[derive(Clone)]
pub struct Konfig {
    /// Origin frontend yang boleh memanggil API dari browser.
    pub asal_cors: Vec<HeaderValue>,
    /// Jatah beruntun untuk /register dan /login per alamat IP.
    pub jatah_beruntun: u32,
    /// Berapa detik sampai jatah bertambah satu.
    pub detik_per_jatah: u64,
    /// `true` hanya kalau app berada di belakang satu reverse proxy milikmu.
    pub percaya_proxy: bool,
}

impl Default for Konfig {
    fn default() -> Self {
        Self {
            asal_cors: Vec::new(),
            jatah_beruntun: 5,
            detik_per_jatah: 12,
            percaya_proxy: false,
        }
    }
}

impl Konfig {
    pub fn dari_env() -> Self {
        let asal_cors = std::env::var("ASAL_CORS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| HeaderValue::from_str(s).expect("ASAL_CORS tidak valid"))
            .collect();

        Self {
            asal_cors,
            percaya_proxy: std::env::var("PERCAYA_PROXY").is_ok_and(|v| v == "true"),
            ..Self::default()
        }
    }
}

/// Alamat IP yang dipakai sebagai kunci pembatas.
#[derive(Clone)]
pub struct KunciIp {
    percaya_proxy: bool,
}

impl KeyExtractor for KunciIp {
    type Key = IpAddr;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
        if self.percaya_proxy {
            // Ambil entri PALING KANAN: itu yang ditambahkan proxy kita.
            // Entri di sebelah kirinya bisa dikarang oleh klien.
            let dari_proxy = req
                .headers()
                .get_all("x-forwarded-for")
                .iter()
                .next_back()
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.rsplit(',').next())
                .and_then(|v| v.trim().parse().ok());
            if let Some(ip) = dari_proxy {
                return Ok(ip);
            }
        }
        req.extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip())
            .ok_or(GovernorError::UnableToExtractKey)
    }
}

pub fn jatah<S>(router: Router<S>, konfig: &Konfig) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let aturan = GovernorConfigBuilder::default()
        .per_second(konfig.detik_per_jatah)
        .burst_size(konfig.jatah_beruntun)
        .key_extractor(KunciIp {
            percaya_proxy: konfig.percaya_proxy,
        })
        .finish()
        .expect("jatah dan jeda harus lebih dari 0");
    let aturan = Arc::new(aturan);

    // Buang catatan IP yang jatahnya sudah penuh lagi, supaya memori tidak
    // terus membesar.
    let pembatas = aturan.limiter().clone();
    tokio::spawn(async move {
        let mut jeda = tokio::time::interval(Duration::from_secs(60));
        loop {
            jeda.tick().await;
            pembatas.retain_recent();
        }
    });

    router.route_layer(GovernorLayer::new(aturan).error_handler(tolak))
}

fn tolak(error: GovernorError) -> Response {
    match error {
        GovernorError::TooManyRequests { wait_time, .. } => (
            [(header::RETRY_AFTER, wait_time.to_string())],
            AppError::Request(
                StatusCode::TOO_MANY_REQUESTS,
                format!("terlalu sering, coba lagi dalam {wait_time} detik"),
            ),
        )
            .into_response(),
        lain => AppError::Internal(lain.to_string()).into_response(),
    }
}

/// Lapisan terluar ditambahkan PALING AKHIR.
pub fn pasang(router: Router, konfig: &Konfig) -> Router {
    let id = HeaderName::from_static("x-request-id");

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(konfig.asal_cors.clone()))
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .max_age(Duration::from_secs(600));

    let catatan = TraceLayer::new_for_http()
        .make_span_with(|req: &Request<Body>| {
            // Path saja, tanpa query string. Header tidak dicatat sama sekali.
            tracing::info_span!(
                "request",
                method = %req.method(),
                path = req.uri().path(),
                id = ?req.headers().get("x-request-id"),
            )
        })
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    router
        // paling dalam
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            Duration::from_secs(10),
        ))
        .layer(cors)
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(catatan)
        .layer(PropagateRequestIdLayer::new(id.clone()))
        .layer(SetRequestIdLayer::new(id, MakeRequestUuid))
    // paling luar
}
