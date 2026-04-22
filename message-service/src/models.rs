use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Conversation {
    pub id: Uuid, pub contract_id: Uuid, pub landlord_id: Uuid, pub tenant_id: Uuid,
    pub subject: Option<String>, pub last_message_at: NaiveDateTime, pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid, pub conversation_id: Uuid, pub sender_id: Uuid,
    pub content: String, pub is_read: bool, pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateConversationRequest {
    pub contract_id: Uuid, pub landlord_id: Uuid, pub tenant_id: Uuid, pub subject: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SendMessageRequest {
    #[validate(length(min = 1, message = "Message cannot be empty"))]
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ConversationWithPreview {
    #[serde(flatten)]
    pub conversation: Conversation,
    pub last_message: Option<String>,
    pub unread_count: i64,
}
