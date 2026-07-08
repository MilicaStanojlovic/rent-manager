use axum::{extract::{Path, Query, State}, routing::{get, post, put}, Json, Router};
use serde::Deserialize;
use shared::{AppError, AppResult, AuthUser};
use uuid::Uuid;
use validator::Validate;
use crate::models::*;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/conversations", get(list_conversations).post(create_conversation))
        .route("/conversations/{id}/messages", get(list_messages).post(send_message))
        .route("/conversations/{id}/read", put(mark_read))
        .route("/unread-count", get(unread_count))
}

async fn create_conversation(State(state): State<AppState>, auth: AuthUser, Json(body): Json<CreateConversationRequest>) -> AppResult<Json<serde_json::Value>> {
    if auth.user_id != body.landlord_id && auth.user_id != body.tenant_id { return Err(AppError::Forbidden); }
    //let existing = sqlx::query_as::<_, Conversation>("SELECT * FROM conversations WHERE contract_id = $1")
    //    .bind(body.contract_id).fetch_optional(&state.db).await?;
    
    let existing = sqlx::query_as::<_, Conversation>(
        "SELECT * FROM conversations WHERE landlord_id = $1 AND tenant_id = $2"
    )
    .bind(body.landlord_id)
    .bind(body.tenant_id)
    .fetch_optional(&state.db).await?;
    
    if let Some(conv) = existing { return Ok(Json(serde_json::to_value(conv).unwrap())); }

    let conv = sqlx::query_as::<_, Conversation>(
        "INSERT INTO conversations (id, contract_id, landlord_id, tenant_id, subject) VALUES ($1,$2,$3,$4,$5) RETURNING *",
    ).bind(Uuid::new_v4()).bind(body.contract_id).bind(body.landlord_id).bind(body.tenant_id).bind(&body.subject)
    .fetch_one(&state.db).await?;

    shared::emit_event(&state.db, "CONVERSATION", conv.id, "ConversationCreated",
        serde_json::json!({"contract_id": body.contract_id}), Some(auth.user_id), Some(&auth.email)).await;
    Ok(Json(serde_json::to_value(conv).unwrap()))
}

async fn list_conversations(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<serde_json::Value>> {
    let convs = sqlx::query_as::<_, Conversation>(
        "SELECT * FROM conversations WHERE landlord_id = $1 OR tenant_id = $1 ORDER BY last_message_at DESC",
    ).bind(auth.user_id).fetch_all(&state.db).await?;

    let mut result = Vec::new();
    for conv in convs {
        let last_msg = sqlx::query_scalar::<_, String>(
            "SELECT content FROM messages WHERE conversation_id = $1 ORDER BY created_at DESC LIMIT 1",
        ).bind(conv.id).fetch_optional(&state.db).await?;
        let unread: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE conversation_id = $1 AND sender_id != $2 AND is_read = FALSE",
        ).bind(conv.id).bind(auth.user_id).fetch_one(&state.db).await?;
        result.push(ConversationWithPreview { conversation: conv, last_message: last_msg, unread_count: unread });
    }
    Ok(Json(serde_json::to_value(result).unwrap()))
}

#[derive(Debug, Deserialize)]
pub struct MessageFilters { pub limit: Option<i64> }

async fn list_messages(State(state): State<AppState>, auth: AuthUser, Path(conv_id): Path<Uuid>, Query(f): Query<MessageFilters>) -> AppResult<Json<serde_json::Value>> {
    let conv = sqlx::query_as::<_, Conversation>("SELECT * FROM conversations WHERE id = $1")
        .bind(conv_id).fetch_optional(&state.db).await?.ok_or(AppError::NotFound("Conversation not found".into()))?;
    if auth.user_id != conv.landlord_id && auth.user_id != conv.tenant_id { return Err(AppError::Forbidden); }

    let messages = sqlx::query_as::<_, Message>(
        "SELECT * FROM messages WHERE conversation_id = $1 ORDER BY created_at ASC LIMIT $2",
    ).bind(conv_id).bind(f.limit.unwrap_or(100).min(200)).fetch_all(&state.db).await?;
    Ok(Json(serde_json::to_value(messages).unwrap()))
}

async fn send_message(State(state): State<AppState>, auth: AuthUser, Path(conv_id): Path<Uuid>, Json(body): Json<SendMessageRequest>) -> AppResult<Json<serde_json::Value>> {
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;
    let conv = sqlx::query_as::<_, Conversation>("SELECT * FROM conversations WHERE id = $1")
        .bind(conv_id).fetch_optional(&state.db).await?.ok_or(AppError::NotFound("Conversation not found".into()))?;
    if auth.user_id != conv.landlord_id && auth.user_id != conv.tenant_id { return Err(AppError::Forbidden); }

    let msg = sqlx::query_as::<_, Message>(
        "INSERT INTO messages (id, conversation_id, sender_id, content) VALUES ($1,$2,$3,$4) RETURNING *",
    ).bind(Uuid::new_v4()).bind(conv_id).bind(auth.user_id).bind(&body.content).fetch_one(&state.db).await?;

    sqlx::query("UPDATE conversations SET last_message_at = NOW() WHERE id = $1").bind(conv_id).execute(&state.db).await?;

    shared::emit_event(&state.db, "MESSAGE", msg.id, "MessageSent",
        serde_json::json!({"conversation_id": conv_id}), Some(auth.user_id), Some(&auth.email)).await;
    Ok(Json(serde_json::to_value(msg).unwrap()))
}

async fn mark_read(State(state): State<AppState>, auth: AuthUser, Path(conv_id): Path<Uuid>) -> AppResult<Json<serde_json::Value>> {
    let updated = sqlx::query("UPDATE messages SET is_read = TRUE WHERE conversation_id = $1 AND sender_id != $2 AND is_read = FALSE")
        .bind(conv_id).bind(auth.user_id).execute(&state.db).await?;
    Ok(Json(serde_json::json!({ "marked_read": updated.rows_affected() })))
}

async fn unread_count(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<serde_json::Value>> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM messages m INNER JOIN conversations c ON c.id = m.conversation_id WHERE (c.landlord_id = $1 OR c.tenant_id = $1) AND m.sender_id != $1 AND m.is_read = FALSE",
    ).bind(auth.user_id).fetch_one(&state.db).await?;
    Ok(Json(serde_json::json!({ "unread": count })))
}
