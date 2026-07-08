use axum::{
    extract::{Path, Query, State},
    routing::{get, post, put},
    Json, Router,
};
use shared::{AppError, AppResult, AuthUser, UserRole};
use uuid::Uuid;
use validator::Validate;
use std::collections::HashMap;
use serde::Deserialize;

use crate::models::*;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_request).get(list_requests))
        .route("/{id}", get(get_request))
        .route("/{id}/status", put(update_status))
        .route("/{id}/history", get(get_status_history))
}

// ─── Kreiranje prijave kvara (samo tenant) ───
#[derive(Debug, Deserialize)]
struct PublicProperty {
    #[allow(dead_code)]
    id: Uuid,
    name: String,
}

async fn get_property_name(state: &AppState, property_id: Uuid) -> String {
    let url = format!("{}/api/properties/internal/{}", state.property_service_url, property_id);

    match state.http_client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => {
            match resp.json::<PublicProperty>().await {
                Ok(property) => property.name,
                Err(e) => {
                    eprintln!("Failed to parse property response: {:?}", e);
                    "nepoznata nekretnina".to_string()
                }
            }
        }
        Ok(resp) => {
            eprintln!("Property service returned status: {}", resp.status());
            "nepoznata nekretnina".to_string()
        }
        Err(e) => {
            eprintln!("Failed to reach property service: {:?}", e);
            "nepoznata nekretnina".to_string()
        }
    }
}

async fn create_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateMaintenanceRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Tenant {
        return Err(AppError::Forbidden);
    }
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let priority = body.priority.unwrap_or_else(|| "MEDIUM".to_string());
    let valid_priorities = ["LOW", "MEDIUM", "HIGH", "URGENT"];
    if !valid_priorities.contains(&priority.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid priority. Must be one of: {:?}", valid_priorities
        )));
    }

    let request = sqlx::query_as::<_, MaintenanceRequest>(
        r#"
        INSERT INTO maintenance_requests
            (id, property_id, tenant_id, landlord_id, title, description, priority, status, category, image_url)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'REPORTED', $8, $9)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(body.property_id)
    .bind(auth.user_id)
    .bind(body.landlord_id)
    .bind(&body.title)
    .bind(&body.description)
    .bind(&priority)
    .bind(&body.category)
    .bind(&body.image_url)
    .fetch_one(&state.db)
    .await?;

    // Zapiši u istoriju
    sqlx::query(
        r#"
        INSERT INTO status_history (id, request_id, old_status, new_status, changed_by, note)
        VALUES ($1, $2, '', 'REPORTED', $3, 'Initial report')
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(request.id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    // ─── Email: nov kvar prijavljen ───
    let property_name = get_property_name(&state, body.property_id).await; 

    let mut data = HashMap::new();
    data.insert("property_name".to_string(), property_name);
    data.insert("title".to_string(), body.title.clone());
    data.insert("priority".to_string(), priority.clone());
    data.insert(
        "category".to_string(),
        body.category.clone().unwrap_or_else(|| "Opšte".to_string()),
    );

    state.notifier.send_notification(
        "diirrektorr@gmail.com",
        Some("Direktor"),
        "MAINTENANCE_REPORTED",
        data,
    ).await;

    Ok(Json(serde_json::to_value(request).unwrap()))
}

// ─── Lista prijava (filtrirana po ulozi) ───

async fn list_requests(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filters): Query<MaintenanceFilters>,
) -> AppResult<Json<serde_json::Value>> {
    let base_query = match auth.role {
        UserRole::Tenant => {
            "SELECT * FROM maintenance_requests WHERE tenant_id = $1".to_string()
        }
        UserRole::Landlord => {
            "SELECT * FROM maintenance_requests WHERE landlord_id = $1".to_string()
        }
        UserRole::SystemAdmin => {
            "SELECT * FROM maintenance_requests WHERE 1=1".to_string()
        }
    };

    // Jednostavniji pristup - koristimo statički query po kombinaciji filtera
    let requests = match (auth.role.clone(), filters.status, filters.priority, filters.property_id) {
        // Bez filtera
        (UserRole::SystemAdmin, None, None, None) => {
            sqlx::query_as::<_, MaintenanceRequest>(
                "SELECT * FROM maintenance_requests ORDER BY created_at DESC"
            )
            .fetch_all(&state.db)
            .await?
        }
        (_, None, None, None) => {
            let q = format!("{} ORDER BY created_at DESC", base_query);
            sqlx::query_as::<_, MaintenanceRequest>(&q)
                .bind(auth.user_id)
                .fetch_all(&state.db)
                .await?
        }
        // Sa status filterom
        (UserRole::SystemAdmin, Some(status), None, None) => {
            sqlx::query_as::<_, MaintenanceRequest>(
                "SELECT * FROM maintenance_requests WHERE status = $1 ORDER BY created_at DESC"
            )
            .bind(status)
            .fetch_all(&state.db)
            .await?
        }
        (_, Some(status), None, None) => {
            let q = format!("{} AND status = $2 ORDER BY created_at DESC", base_query);
            sqlx::query_as::<_, MaintenanceRequest>(&q)
                .bind(auth.user_id)
                .bind(status)
                .fetch_all(&state.db)
                .await?
        }
        // Sa property filterom
        (UserRole::SystemAdmin, None, None, Some(property_id)) => {
            sqlx::query_as::<_, MaintenanceRequest>(
                "SELECT * FROM maintenance_requests WHERE property_id = $1 ORDER BY created_at DESC"
            )
            .bind(property_id)
            .fetch_all(&state.db)
            .await?
        }
        (_, None, None, Some(property_id)) => {
            let q = format!("{} AND property_id = $2 ORDER BY created_at DESC", base_query);
            sqlx::query_as::<_, MaintenanceRequest>(&q)
                .bind(auth.user_id)
                .bind(property_id)
                .fetch_all(&state.db)
                .await?
        }
        // Ostale kombinacije - defaultni query bez dodatnih filtera
        _ => {
            if auth.role == UserRole::SystemAdmin {
                sqlx::query_as::<_, MaintenanceRequest>(
                    "SELECT * FROM maintenance_requests ORDER BY created_at DESC"
                )
                .fetch_all(&state.db)
                .await?
            } else {
                let q = format!("{} ORDER BY created_at DESC", base_query);
                sqlx::query_as::<_, MaintenanceRequest>(&q)
                    .bind(auth.user_id)
                    .fetch_all(&state.db)
                    .await?
            }
        }
    };

    Ok(Json(serde_json::to_value(requests).unwrap()))
}

// ─── Detalj prijave ───

async fn get_request(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let request = sqlx::query_as::<_, MaintenanceRequest>(
        "SELECT * FROM maintenance_requests WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Maintenance request not found".into()))?;

    Ok(Json(serde_json::to_value(request).unwrap()))
}

// ─── Promena statusa (landlord ili admin) ───

async fn update_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateStatusWithNoteRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let valid_statuses = ["REPORTED", "IN_PROGRESS", "RESOLVED", "CLOSED"];
    if !valid_statuses.contains(&body.status.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid status. Must be one of: {:?}", valid_statuses
        )));
    }

    // Dohvati trenutni status
    let current = sqlx::query_as::<_, MaintenanceRequest>(
        "SELECT * FROM maintenance_requests WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Maintenance request not found".into()))?;

    // Update resolved_at ako se rešava
    let resolved_at = if body.status == "RESOLVED" {
        Some(chrono::Utc::now().naive_utc())
    } else {
        current.resolved_at
    };

    let updated = sqlx::query_as::<_, MaintenanceRequest>(
        r#"
        UPDATE maintenance_requests
        SET status = $1, resolved_at = $2, updated_at = NOW()
        WHERE id = $3
        RETURNING *
        "#,
    )
    .bind(&body.status)
    .bind(resolved_at)
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    // Zapiši promenu u istoriju
    sqlx::query(
        r#"
        INSERT INTO status_history (id, request_id, old_status, new_status, changed_by, note)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(id)
    .bind(&current.status)
    .bind(&body.status)
    .bind(auth.user_id)
    .bind(&body.note)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(updated).unwrap()))
}

// ─── Istorija promena statusa ───

async fn get_status_history(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let history = sqlx::query_as::<_, StatusHistory>(
        "SELECT * FROM status_history WHERE request_id = $1 ORDER BY created_at ASC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(history).unwrap()))
}
