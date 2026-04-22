use axum::{
    extract::{Multipart, State},
    routing::post,
    Json, Router,
};
use shared::{AppError, AppResult, AuthUser};
use std::path::PathBuf;
use uuid::Uuid;

use crate::AppState;

const UPLOAD_DIR: &str = "./uploads";
const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10MB

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(upload_file))
}

/// Prihvata multipart upload, čuva fajl lokalno, vraća URL
async fn upload_file(
    _auth: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<serde_json::Value>> {
    // Kreiraj upload direktorijum ako ne postoji
    tokio::fs::create_dir_all(UPLOAD_DIR)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create upload dir: {}", e)))?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Multipart error: {}", e)))?
    {
        let original_name = field
            .file_name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let content_type = field
            .content_type()
            .map(|s| s.to_string())
            .unwrap_or_default();

        // Validacija tipa fajla
        let allowed_types = ["image/jpeg", "image/png", "image/webp", "application/pdf"];
        if !allowed_types.iter().any(|t| content_type.starts_with(t)) {
            return Err(AppError::BadRequest(format!(
                "File type '{}' not allowed. Allowed: JPEG, PNG, WebP, PDF",
                content_type
            )));
        }

        let data = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(format!("Failed to read file: {}", e)))?;

        if data.len() > MAX_FILE_SIZE {
            return Err(AppError::BadRequest("File too large (max 10MB)".into()));
        }

        // Generiši unikatan filename
        let extension = get_extension(&original_name, &content_type);
        let file_id = Uuid::new_v4();
        let filename = format!("{}.{}", file_id, extension);
        let filepath = PathBuf::from(UPLOAD_DIR).join(&filename);

        tokio::fs::write(&filepath, &data)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to save file: {}", e)))?;

        let file_url = format!("/uploads/{}", filename);

        tracing::info!(
            "File uploaded: {} ({}, {} bytes) -> {}",
            original_name, content_type, data.len(), file_url
        );

        return Ok(Json(serde_json::json!({
            "url": file_url,
            "filename": filename,
            "original_name": original_name,
            "content_type": content_type,
            "size": data.len(),
        })));
    }

    Err(AppError::BadRequest("No file provided".into()))
}

fn get_extension(filename: &str, content_type: &str) -> String {
    // Pokušaj iz originalnog fajla
    if let Some(ext) = filename.rsplit('.').next() {
        let ext = ext.to_lowercase();
        if ["jpg", "jpeg", "png", "webp", "pdf"].contains(&ext.as_str()) {
            return ext;
        }
    }
    // Fallback iz content type-a
    match content_type {
        "image/jpeg" => "jpg".to_string(),
        "image/png" => "png".to_string(),
        "image/webp" => "webp".to_string(),
        "application/pdf" => "pdf".to_string(),
        _ => "bin".to_string(),
    }
}
