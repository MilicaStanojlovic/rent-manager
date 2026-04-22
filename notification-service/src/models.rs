use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Tipovi notifikacija koje sistem podržava
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NotificationType {
    ContractCreated,
    ContractExpiring,
    PaymentDue,
    PaymentOverdue,
    PaymentReceived,
    MaintenanceReported,
    MaintenanceStatusChanged,
    GeneralMessage,
}

impl std::fmt::Display for NotificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContractCreated => write!(f, "CONTRACT_CREATED"),
            Self::ContractExpiring => write!(f, "CONTRACT_EXPIRING"),
            Self::PaymentDue => write!(f, "PAYMENT_DUE"),
            Self::PaymentOverdue => write!(f, "PAYMENT_OVERDUE"),
            Self::PaymentReceived => write!(f, "PAYMENT_RECEIVED"),
            Self::MaintenanceReported => write!(f, "MAINTENANCE_REPORTED"),
            Self::MaintenanceStatusChanged => write!(f, "MAINTENANCE_STATUS_CHANGED"),
            Self::GeneralMessage => write!(f, "GENERAL_MESSAGE"),
        }
    }
}

impl NotificationType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "CONTRACT_CREATED" => Some(Self::ContractCreated),
            "CONTRACT_EXPIRING" => Some(Self::ContractExpiring),
            "PAYMENT_DUE" => Some(Self::PaymentDue),
            "PAYMENT_OVERDUE" => Some(Self::PaymentOverdue),
            "PAYMENT_RECEIVED" => Some(Self::PaymentReceived),
            "MAINTENANCE_REPORTED" => Some(Self::MaintenanceReported),
            "MAINTENANCE_STATUS_CHANGED" => Some(Self::MaintenanceStatusChanged),
            "GENERAL_MESSAGE" => Some(Self::GeneralMessage),
            _ => None,
        }
    }
}

/// Status slanja notifikacije
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeliveryStatus {
    Pending,
    Sent,
    Failed,
    Retrying,
}

impl std::fmt::Display for DeliveryStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => write!(f, "PENDING"),
            Self::Sent => write!(f, "SENT"),
            Self::Failed => write!(f, "FAILED"),
            Self::Retrying => write!(f, "RETRYING"),
        }
    }
}

// ─── Notification record u bazi ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Notification {
    pub id: Uuid,
    pub recipient_email: String,
    pub recipient_name: Option<String>,
    pub notification_type: String,
    pub subject: String,
    pub body: String,
    pub status: String,
    pub retry_count: i32,
    pub max_retries: i32,
    pub error_message: Option<String>,
    pub sent_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

// ─── API Request za slanje notifikacije ───

#[derive(Debug, Deserialize, Validate)]
pub struct SendNotificationRequest {
    #[validate(email(message = "Invalid recipient email"))]
    pub recipient_email: String,
    pub recipient_name: Option<String>,
    pub notification_type: String,
    /// Promenljive za šablon (npr. {"tenant_name": "Marko", "amount": "350"})
    pub template_data: Option<serde_json::Value>,
    /// Opciono: custom subject i body (zamenjuju šablon)
    pub custom_subject: Option<String>,
    pub custom_body: Option<String>,
}

// ─── Filteri za pregled notifikacija ───

#[derive(Debug, Deserialize)]
pub struct NotificationFilters {
    pub status: Option<String>,
    pub notification_type: Option<String>,
    pub recipient_email: Option<String>,
    pub limit: Option<i64>,
}

// ─── Stats ───

#[derive(Debug, Serialize)]
pub struct NotificationStats {
    pub total: i64,
    pub sent: i64,
    pub failed: i64,
    pub pending: i64,
    pub retrying: i64,
}
