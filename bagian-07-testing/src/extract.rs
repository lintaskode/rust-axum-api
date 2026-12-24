//! Extractor bawaan Axum yang gagalnya kita ubah jadi `AppError`.

use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Query},
    response::{IntoResponse, Response},
};

use crate::error::AppError;

#[derive(FromRequest)]
#[from_request(via(Json), rejection(AppError))]
pub struct JsonApi<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(AppError))]
pub struct PathApi<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(Query), rejection(AppError))]
pub struct QueryApi<T>(pub T);

impl<T: serde::Serialize> IntoResponse for JsonApi<T> {
    fn into_response(self) -> Response {
        Json(self.0).into_response()
    }
}
