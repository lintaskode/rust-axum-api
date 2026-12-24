use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("data tidak ditemukan")]
    TidakDitemukan,

    #[error("{0}")]
    Validasi(&'static str),

    /// Request-nya sendiri yang bermasalah (JSON rusak, tipe salah, dst).
    #[error("{1}")]
    Request(StatusCode, String),

    #[error("terjadi kesalahan di server")]
    Database(#[from] sqlx::Error),
}

impl AppError {
    fn status_dan_kode(&self) -> (StatusCode, &'static str) {
        match self {
            Self::TidakDitemukan => (StatusCode::NOT_FOUND, "tidak_ditemukan"),
            Self::Validasi(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validasi"),
            Self::Request(status, _) => (*status, "request_tidak_valid"),
            Self::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "kesalahan_server"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, kode) = self.status_dan_kode();

        // Detail untuk log, bukan untuk klien.
        if let Self::Database(sebab) = &self {
            tracing::error!(error = %sebab, "query gagal");
        }

        let body = json!({ "error": { "kode": kode, "pesan": self.to_string() } });
        (status, Json(body)).into_response()
    }
}

impl From<JsonRejection> for AppError {
    fn from(r: JsonRejection) -> Self {
        Self::Request(r.status(), r.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(r: PathRejection) -> Self {
        Self::Request(r.status(), r.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(r: QueryRejection) -> Self {
        Self::Request(r.status(), r.body_text())
    }
}
