use axum::{
    extract::{Multipart, Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use shared::{AppError, AppResult, AuthUser};
use uuid::Uuid;

use crate::AppState;

pub fn version_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_versions).post(upload_version))
        .route("/latest", get(get_latest_version))
}

pub fn audit_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_audit_logs))
}

// ─── Models ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ContractVersion {
    pub id: Uuid,
    pub contract_id: Uuid,
    pub version_number: i32,
    pub file_url: String,
    pub file_hash: String,
    pub file_size: Option<i64>,
    pub uploaded_by: Uuid,
    pub notes: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub actor_id: Uuid,
    pub actor_email: Option<String>,
    pub old_value: Option<serde_json::Value>,
    pub new_value: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct AuditFilters {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub limit: Option<i64>,
}

// ─── Audit helper (poziva se iz handlera) ───

pub async fn log_audit(
    pool: &sqlx::PgPool,
    entity_type: &str,
    entity_id: Uuid,
    action: &str,
    actor_id: Uuid,
    actor_email: Option<&str>,
    old_value: Option<serde_json::Value>,
    new_value: Option<serde_json::Value>,
) {
    let _ = sqlx::query(
        "INSERT INTO audit_log (id, entity_type, entity_id, action, actor_id, actor_email, old_value, new_value) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(Uuid::new_v4()).bind(entity_type).bind(entity_id).bind(action)
    .bind(actor_id).bind(actor_email).bind(old_value).bind(new_value)
    .execute(pool)
    .await;
}

// ─── Version Handlers ───

const UPLOAD_DIR: &str = "./uploads/contracts";

async fn upload_version(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(contract_id): Path<Uuid>,
    mut multipart: Multipart,
) -> AppResult<Json<serde_json::Value>> {
    tokio::fs::create_dir_all(UPLOAD_DIR).await.map_err(|e| AppError::Internal(e.to_string()))?;

    let next_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_number), 0) + 1 FROM contract_versions WHERE contract_id = $1",
    )
    .bind(contract_id)
    .fetch_one(&state.db)
    .await?;

    let mut notes: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| AppError::BadRequest(e.to_string()))? {
        let name = field.name().map(|s| s.to_string()).unwrap_or_default();

        if name == "notes" { notes = field.text().await.ok(); continue; }
        if name != "file" { continue; }

        let data = field.bytes().await.map_err(|e| AppError::BadRequest(e.to_string()))?;
        if data.len() > 20 * 1024 * 1024 { return Err(AppError::BadRequest("File too large (max 20MB)".into())); }

        let mut hasher = Sha256::new();
        hasher.update(&data);
        let hash = format!("{:x}", hasher.finalize());

        let filename = format!("{}_v{}.pdf", contract_id, next_version);
        let filepath = format!("{}/{}", UPLOAD_DIR, filename);
        tokio::fs::write(&filepath, &data).await.map_err(|e| AppError::Internal(e.to_string()))?;

        let file_url = format!("/uploads/contracts/{}", filename);

        let version = sqlx::query_as::<_, ContractVersion>(
            "INSERT INTO contract_versions (id, contract_id, version_number, file_url, file_hash, file_size, uploaded_by, notes) VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *",
        )
        .bind(Uuid::new_v4()).bind(contract_id).bind(next_version)
        .bind(&file_url).bind(&hash).bind(data.len() as i64)
        .bind(auth.user_id).bind(&notes)
        .fetch_one(&state.db)
        .await?;

        log_audit(&state.db, "CONTRACT_VERSION", contract_id, "UPLOADED", auth.user_id, Some(&auth.email),
            None, Some(serde_json::json!({"version": next_version, "hash": hash}))).await;

        shared::emit_event(&state.db, "CONTRACT", contract_id, "VersionUploaded",
            serde_json::json!({"version": next_version, "hash": hash, "file_size": data.len()}),
            Some(auth.user_id), Some(&auth.email)).await;

        return Ok(Json(serde_json::to_value(version).unwrap()));
    }

    Err(AppError::BadRequest("No file provided".into()))
}

async fn list_versions(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(contract_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let versions = sqlx::query_as::<_, ContractVersion>(
        "SELECT * FROM contract_versions WHERE contract_id = $1 ORDER BY version_number DESC",
    )
    .bind(contract_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(versions).unwrap()))
}

async fn get_latest_version(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(contract_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let version = sqlx::query_as::<_, ContractVersion>(
        "SELECT * FROM contract_versions WHERE contract_id = $1 ORDER BY version_number DESC LIMIT 1",
    )
    .bind(contract_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("No versions found".into()))?;

    Ok(Json(serde_json::to_value(version).unwrap()))
}

async fn list_audit_logs(
    State(state): State<AppState>,
    _auth: AuthUser,
    axum::extract::Query(filters): axum::extract::Query<AuditFilters>,
) -> AppResult<Json<serde_json::Value>> {
    let limit = filters.limit.unwrap_or(50).min(200);

    let logs = match (&filters.entity_type, &filters.entity_id) {
        (Some(etype), Some(eid)) => {
            sqlx::query_as::<_, AuditLog>(
                "SELECT * FROM audit_log WHERE entity_type = $1 AND entity_id = $2 ORDER BY created_at DESC LIMIT $3",
            ).bind(etype).bind(eid).bind(limit).fetch_all(&state.db).await?
        }
        (Some(etype), None) => {
            sqlx::query_as::<_, AuditLog>(
                "SELECT * FROM audit_log WHERE entity_type = $1 ORDER BY created_at DESC LIMIT $2",
            ).bind(etype).bind(limit).fetch_all(&state.db).await?
        }
        _ => {
            sqlx::query_as::<_, AuditLog>(
                "SELECT * FROM audit_log ORDER BY created_at DESC LIMIT $1",
            ).bind(limit).fetch_all(&state.db).await?
        }
    };

    Ok(Json(serde_json::to_value(logs).unwrap()))
}
