use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// ─── Property ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Property {
    pub id: Uuid,
    pub landlord_id: Uuid,
    pub name: String,
    pub address: String,
    pub city: String,
    pub property_type: String,
    pub size_sqm: Option<f64>,
    pub rooms: Option<i32>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub is_active: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreatePropertyRequest {
    #[validate(length(min = 1, message = "Name is required"))]
    pub name: String,
    #[validate(length(min = 1, message = "Address is required"))]
    pub address: String,
    pub city: String,
    pub property_type: String,
    pub size_sqm: Option<f64>,
    pub rooms: Option<i32>,
    pub description: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePropertyRequest {
    pub name: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub property_type: Option<String>,
    pub size_sqm: Option<f64>,
    pub rooms: Option<i32>,
    pub description: Option<String>,
    pub image_url: Option<String>,
}

// ─── Contract ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Contract {
    pub id: Uuid,
    pub property_id: Uuid,
    pub landlord_id: Uuid,
    pub tenant_id: Uuid,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub monthly_rent: f64,
    pub deposit: f64,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateContractRequest {
    pub property_id: Uuid,
    pub tenant_id: Uuid,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    #[validate(range(min = 0.0, message = "Rent must be positive"))]
    pub monthly_rent: f64,
    #[validate(range(min = 0.0, message = "Deposit must be positive"))]
    pub deposit: f64,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateContractStatusRequest {
    pub status: String,
}
