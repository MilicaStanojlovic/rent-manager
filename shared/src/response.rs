use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub data: T,
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> impl IntoResponse {
        (StatusCode::OK, Json(json!({ "data": data })))
    }

    pub fn created(data: T) -> impl IntoResponse {
        (StatusCode::CREATED, Json(json!({ "data": data })))
    }
}

pub fn no_content() -> impl IntoResponse {
    StatusCode::NO_CONTENT
}
