use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// ─── Maintenance Request (prijava kvara) ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct MaintenanceRequest {
    pub id: Uuid,
    pub property_id: Uuid,
    pub tenant_id: Uuid,
    pub landlord_id: Uuid,
    pub title: String,
    pub description: String,
    pub priority: String,          // LOW, MEDIUM, HIGH, URGENT
    pub status: String,            // REPORTED, IN_PROGRESS, RESOLVED, CLOSED
    pub category: Option<String>,  // PLUMBING, ELECTRICAL, HVAC, GENERAL, OTHER
    pub image_url: Option<String>,
    pub resolved_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateMaintenanceRequest {
    pub property_id: Uuid,
    pub landlord_id: Uuid,
    #[validate(length(min = 3, message = "Title must be at least 3 characters"))]
    pub title: String,
    #[validate(length(min = 10, message = "Description must be at least 10 characters"))]
    pub description: String,
    pub priority: Option<String>,
    pub category: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct MaintenanceFilters {
    pub property_id: Option<Uuid>,
    pub status: Option<String>,
    pub priority: Option<String>,
}

// ─── Status History (istorija promena statusa) ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct StatusHistory {
    pub id: Uuid,
    pub request_id: Uuid,
    pub old_status: String,
    pub new_status: String,
    pub changed_by: Uuid,
    pub note: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusWithNoteRequest {
    pub status: String,
    pub note: Option<String>,
}
