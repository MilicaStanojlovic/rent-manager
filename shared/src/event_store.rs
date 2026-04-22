use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DomainEvent {
    pub id: Uuid,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub event_type: String,
    pub event_data: serde_json::Value,
    pub actor_id: Option<Uuid>,
    pub actor_email: Option<String>,
    pub version: i64,
    pub created_at: chrono::NaiveDateTime,
}

pub async fn emit_event(
    pool: &PgPool, aggregate_type: &str, aggregate_id: Uuid,
    event_type: &str, event_data: serde_json::Value,
    actor_id: Option<Uuid>, actor_email: Option<&str>,
) {
    let next_version: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) + 1 FROM events WHERE aggregate_type = $1 AND aggregate_id = $2",
    ).bind(aggregate_type).bind(aggregate_id).fetch_one(pool).await.unwrap_or(1);

    let _ = sqlx::query(
        "INSERT INTO events (id, aggregate_type, aggregate_id, event_type, event_data, actor_id, actor_email, version) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
    ).bind(Uuid::new_v4()).bind(aggregate_type).bind(aggregate_id).bind(event_type)
    .bind(&event_data).bind(actor_id).bind(actor_email).bind(next_version)
    .execute(pool).await;
}

pub async fn get_events(pool: &PgPool, aggregate_type: &str, aggregate_id: Uuid) -> Result<Vec<DomainEvent>, sqlx::Error> {
    sqlx::query_as::<_, DomainEvent>(
        "SELECT * FROM events WHERE aggregate_type = $1 AND aggregate_id = $2 ORDER BY version ASC",
    ).bind(aggregate_type).bind(aggregate_id).fetch_all(pool).await
}

pub async fn get_recent_events(pool: &PgPool, limit: i64) -> Result<Vec<DomainEvent>, sqlx::Error> {
    sqlx::query_as::<_, DomainEvent>("SELECT * FROM events ORDER BY created_at DESC LIMIT $1")
        .bind(limit).fetch_all(pool).await
}
