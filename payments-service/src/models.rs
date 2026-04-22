use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// ─── Obligation (mesečna obaveza) ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Obligation {
    pub id: Uuid,
    pub contract_id: Uuid,
    pub tenant_id: Uuid,
    pub landlord_id: Uuid,
    pub obligation_type: String,      // RENT, UTILITIES, OTHER
    pub amount: f64,
    pub due_date: NaiveDate,
    pub status: String,                // PENDING, PAID, OVERDUE, PARTIALLY_PAID
    pub description: Option<String>,
    pub is_auto: bool,
    pub period_month: Option<i32>,
    pub period_year: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateObligationRequest {
    pub contract_id: Uuid,
    pub tenant_id: Uuid,
    pub obligation_type: String,
    #[validate(range(min = 0.01, message = "Amount must be positive"))]
    pub amount: f64,
    pub due_date: NaiveDate,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateObligationStatusRequest {
    pub status: String,
}

// ─── Payment (uplata) ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub obligation_id: Uuid,
    pub tenant_id: Uuid,
    pub amount: f64,
    pub payment_date: NaiveDate,
    pub payment_method: Option<String>,  // CASH, TRANSFER, CARD
    pub proof_url: Option<String>,       // link ka dokazu uplate
    pub note: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreatePaymentRequest {
    pub obligation_id: Uuid,
    #[validate(range(min = 0.01, message = "Amount must be positive"))]
    pub amount: f64,
    pub payment_date: NaiveDate,
    pub payment_method: Option<String>,
    pub proof_url: Option<String>,
    pub note: Option<String>,
}

// ─── Summary DTO ───

#[derive(Debug, Serialize)]
pub struct ObligationSummary {
    pub total_obligations: i64,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub outstanding_amount: f64,
    pub overdue_count: i64,
}

// ─── Contract Sync (keš ugovora za auto-generisanje) ───

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ContractSync {
    pub id: Uuid,
    pub property_id: Uuid,
    pub landlord_id: Uuid,
    pub tenant_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub monthly_rent: f64,
    pub status: String,
    pub payment_day: i32,
    pub auto_generate: bool,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterContractRequest {
    pub id: Uuid,
    pub property_id: Uuid,
    pub landlord_id: Uuid,
    pub tenant_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    #[validate(range(min = 0.01, message = "Monthly rent must be positive"))]
    pub monthly_rent: f64,
    /// Dan u mesecu kada dospeva obaveza (1-28)
    pub payment_day: Option<i32>,
}
