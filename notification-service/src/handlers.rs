use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use shared::{AppError, AppResult, AuthUser, UserRole};
use uuid::Uuid;
use validator::Validate;

use crate::models::*;
use crate::templates;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(send_notification).get(list_notifications))
        .route("/{id}", get(get_notification))
        .route("/{id}/retry", post(retry_notification))
        .route("/stats", get(get_stats))
}

// ─── Slanje notifikacije ───

async fn send_notification(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(body): Json<SendNotificationRequest>,
) -> AppResult<Json<serde_json::Value>> {
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let notification_type = NotificationType::from_str(&body.notification_type)
        .ok_or_else(|| AppError::BadRequest(format!(
            "Unknown notification type: {}", body.notification_type
        )))?;

    // Odredi subject i body
    let (subject, html_body) = if let (Some(subj), Some(bd)) = (&body.custom_subject, &body.custom_body) {
        (subj.clone(), bd.clone())
    } else {
        let template = templates::get_template(&notification_type);
        let mut data = body
            .template_data
            .as_ref()
            .map(templates::json_to_map)
            .unwrap_or_default();

        // Dodaj recipient_name u data ako postoji
        if let Some(ref name) = body.recipient_name {
            data.entry("recipient_name".to_string())
                .or_insert_with(|| name.clone());
        }

        let rendered_subject = templates::render_template(&template.subject, &data);
        let rendered_body = templates::render_template(&template.body, &data);
        (rendered_subject, rendered_body)
    };

    // Sačuvaj u bazi
    let notification = sqlx::query_as::<_, Notification>(
        r#"
        INSERT INTO notifications
            (id, recipient_email, recipient_name, notification_type, subject, body, status, retry_count, max_retries)
        VALUES ($1, $2, $3, $4, $5, $6, 'PENDING', 0, 3)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&body.recipient_email)
    .bind(&body.recipient_name)
    .bind(notification_type.to_string())
    .bind(&subject)
    .bind(&html_body)
    .fetch_one(&state.db)
    .await?;

    // Pokušaj slanje
    let send_result = state
        .email_sender
        .send(
            &body.recipient_email,
            body.recipient_name.as_deref(),
            &subject,
            &html_body,
        )
        .await;

    // Update status u bazi
    match send_result {
        Ok(()) => {
            sqlx::query(
                "UPDATE notifications SET status = 'SENT', sent_at = NOW(), updated_at = NOW() WHERE id = $1",
            )
            .bind(notification.id)
            .execute(&state.db)
            .await?;

            let updated = sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications WHERE id = $1",
            )
            .bind(notification.id)
            .fetch_one(&state.db)
            .await?;

            Ok(Json(serde_json::to_value(updated).unwrap()))
        }
        Err(error_msg) => {
            sqlx::query(
                "UPDATE notifications SET status = 'FAILED', error_message = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(&error_msg)
            .bind(notification.id)
            .execute(&state.db)
            .await?;

            tracing::error!("Failed to send email to {}: {}", body.recipient_email, error_msg);

            let updated = sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications WHERE id = $1",
            )
            .bind(notification.id)
            .fetch_one(&state.db)
            .await?;

            Ok(Json(serde_json::to_value(updated).unwrap()))
        }
    }
}

// ─── Lista notifikacija ───

async fn list_notifications(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filters): Query<NotificationFilters>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::SystemAdmin && auth.role != UserRole::Landlord {
        return Err(AppError::Forbidden);
    }

    let limit = filters.limit.unwrap_or(50).min(200);

    let notifications = match (&filters.status, &filters.notification_type) {
        (Some(status), Some(ntype)) => {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications WHERE status = $1 AND notification_type = $2 ORDER BY created_at DESC LIMIT $3",
            )
            .bind(status)
            .bind(ntype)
            .bind(limit)
            .fetch_all(&state.db)
            .await?
        }
        (Some(status), None) => {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications WHERE status = $1 ORDER BY created_at DESC LIMIT $2",
            )
            .bind(status)
            .bind(limit)
            .fetch_all(&state.db)
            .await?
        }
        (None, Some(ntype)) => {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications WHERE notification_type = $1 ORDER BY created_at DESC LIMIT $2",
            )
            .bind(ntype)
            .bind(limit)
            .fetch_all(&state.db)
            .await?
        }
        (None, None) => {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications ORDER BY created_at DESC LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&state.db)
            .await?
        }
    };

    Ok(Json(serde_json::to_value(notifications).unwrap()))
}

// ─── Detalj notifikacije ───

async fn get_notification(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let notification = sqlx::query_as::<_, Notification>(
        "SELECT * FROM notifications WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Notification not found".into()))?;

    Ok(Json(serde_json::to_value(notification).unwrap()))
}

// ─── Retry slanja ───

async fn retry_notification(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let notification = sqlx::query_as::<_, Notification>(
        "SELECT * FROM notifications WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Notification not found".into()))?;

    if notification.status == "SENT" {
        return Err(AppError::BadRequest("Notification already sent".into()));
    }

    if notification.retry_count >= notification.max_retries {
        return Err(AppError::BadRequest(format!(
            "Max retries ({}) reached", notification.max_retries
        )));
    }

    // Update status na RETRYING
    sqlx::query(
        "UPDATE notifications SET status = 'RETRYING', retry_count = retry_count + 1, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .execute(&state.db)
    .await?;

    // Pokušaj ponovo
    let send_result = state
        .email_sender
        .send(
            &notification.recipient_email,
            notification.recipient_name.as_deref(),
            &notification.subject,
            &notification.body,
        )
        .await;

    match send_result {
        Ok(()) => {
            sqlx::query(
                "UPDATE notifications SET status = 'SENT', sent_at = NOW(), error_message = NULL, updated_at = NOW() WHERE id = $1",
            )
            .bind(id)
            .execute(&state.db)
            .await?;
        }
        Err(error_msg) => {
            sqlx::query(
                "UPDATE notifications SET status = 'FAILED', error_message = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(&error_msg)
            .bind(id)
            .execute(&state.db)
            .await?;
        }
    }

    let updated = sqlx::query_as::<_, Notification>(
        "SELECT * FROM notifications WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(updated).unwrap()))
}

// ─── Statistika notifikacija ───

async fn get_stats(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let stats = sqlx::query_as::<_, (i64, i64, i64, i64, i64)>(
        r#"
        SELECT
            COUNT(*) as total,
            COUNT(CASE WHEN status = 'SENT' THEN 1 END) as sent,
            COUNT(CASE WHEN status = 'FAILED' THEN 1 END) as failed,
            COUNT(CASE WHEN status = 'PENDING' THEN 1 END) as pending,
            COUNT(CASE WHEN status = 'RETRYING' THEN 1 END) as retrying
        FROM notifications
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let result = NotificationStats {
        total: stats.0,
        sent: stats.1,
        failed: stats.2,
        pending: stats.3,
        retrying: stats.4,
    };

    Ok(Json(serde_json::to_value(result).unwrap()))
}
