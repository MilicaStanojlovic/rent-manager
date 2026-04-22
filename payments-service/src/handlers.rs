use axum::{
    extract::{Path, Query, State},
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use shared::{AppError, AppResult, AuthUser, UserRole};
use uuid::Uuid;
use validator::Validate;

use crate::models::*;
use crate::AppState;

// ─── Routes ───

pub fn obligation_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_obligation).get(list_obligations))
        .route("/{id}", get(get_obligation))
        .route("/{id}/status", put(update_obligation_status))
        .route("/summary", get(get_summary))
}

pub fn payment_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_payment).get(list_payments))
        .route("/{id}", get(get_payment))
}

pub fn contract_sync_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(register_contract).get(list_synced_contracts))
        .route("/{id}", put(update_synced_contract))
}

// ─── Query params ───

#[derive(Debug, Deserialize)]
pub struct ObligationFilters {
    pub contract_id: Option<Uuid>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PaymentFilters {
    pub obligation_id: Option<Uuid>,
}

// ─── Obligation Handlers ───

async fn create_obligation(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateObligationRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let obligation = sqlx::query_as::<_, Obligation>(
        r#"
        INSERT INTO obligations (id, contract_id, tenant_id, landlord_id, obligation_type, amount, due_date, status, description, is_auto)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'PENDING', $8, FALSE)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(body.contract_id)
    .bind(body.tenant_id)
    .bind(auth.user_id)
    .bind(&body.obligation_type)
    .bind(body.amount)
    .bind(body.due_date)
    .bind(&body.description)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(obligation).unwrap()))
}

async fn list_obligations(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filters): Query<ObligationFilters>,
) -> AppResult<Json<serde_json::Value>> {
    let mut query = String::from("SELECT * FROM obligations WHERE 1=1");
    let mut bind_index = 1;

    // Filtriranje po ulozi
    match auth.role {
        UserRole::Landlord => {
            query.push_str(&format!(" AND landlord_id = ${}", bind_index));
            bind_index += 1;
        }
        UserRole::Tenant => {
            query.push_str(&format!(" AND tenant_id = ${}", bind_index));
            bind_index += 1;
        }
        UserRole::SystemAdmin => {}
    }

    if filters.contract_id.is_some() {
        query.push_str(&format!(" AND contract_id = ${}", bind_index));
        bind_index += 1;
    }
    if filters.status.is_some() {
        query.push_str(&format!(" AND status = ${}", bind_index));
        // bind_index += 1; // poslednji bind
    }

    query.push_str(" ORDER BY due_date DESC");

    let mut q = sqlx::query_as::<_, Obligation>(&query);

    match auth.role {
        UserRole::Landlord | UserRole::Tenant => {
            q = q.bind(auth.user_id);
        }
        UserRole::SystemAdmin => {}
    }

    if let Some(contract_id) = filters.contract_id {
        q = q.bind(contract_id);
    }
    if let Some(ref status) = filters.status {
        q = q.bind(status);
    }

    let obligations = q.fetch_all(&state.db).await?;
    Ok(Json(serde_json::to_value(obligations).unwrap()))
}

async fn get_obligation(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let obligation = sqlx::query_as::<_, Obligation>("SELECT * FROM obligations WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Obligation not found".into()))?;

    Ok(Json(serde_json::to_value(obligation).unwrap()))
}

async fn update_obligation_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateObligationStatusRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let valid_statuses = ["PENDING", "PAID", "OVERDUE", "PARTIALLY_PAID"];
    if !valid_statuses.contains(&body.status.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid status. Must be one of: {:?}", valid_statuses
        )));
    }

    let obligation = sqlx::query_as::<_, Obligation>(
        "UPDATE obligations SET status = $1, updated_at = NOW() WHERE id = $2 AND landlord_id = $3 RETURNING *",
    )
    .bind(&body.status)
    .bind(id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Obligation not found".into()))?;

    Ok(Json(serde_json::to_value(obligation).unwrap()))
}

async fn get_summary(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let (user_filter_col, user_id) = match auth.role {
        UserRole::Landlord => ("landlord_id", auth.user_id),
        UserRole::Tenant => ("tenant_id", auth.user_id),
        UserRole::SystemAdmin => {
            // Za admina - svi podaci
            let summary = sqlx::query_as::<_, (i64, f64, f64, i64)>(
                r#"
                SELECT
                    COUNT(*) as total,
                    COALESCE(SUM(amount), 0) as total_amount,
                    COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid,
                    COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue
                FROM obligations
                "#,
            )
            .fetch_one(&state.db)
            .await?;

            let result = ObligationSummary {
                total_obligations: summary.0,
                total_amount: summary.1,
                paid_amount: summary.2,
                outstanding_amount: summary.1 - summary.2,
                overdue_count: summary.3,
            };
            return Ok(Json(serde_json::to_value(result).unwrap()));
        }
    };

    let query = format!(
        r#"
        SELECT
            COUNT(*) as total,
            COALESCE(SUM(amount), 0) as total_amount,
            COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid,
            COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue
        FROM obligations
        WHERE {} = $1
        "#,
        user_filter_col
    );

    let summary = sqlx::query_as::<_, (i64, f64, f64, i64)>(&query)
        .bind(user_id)
        .fetch_one(&state.db)
        .await?;

    let result = ObligationSummary {
        total_obligations: summary.0,
        total_amount: summary.1,
        paid_amount: summary.2,
        outstanding_amount: summary.1 - summary.2,
        overdue_count: summary.3,
    };

    Ok(Json(serde_json::to_value(result).unwrap()))
}

// ─── Payment Handlers ───

async fn create_payment(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreatePaymentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Proveri da obaveza postoji
    let obligation = sqlx::query_as::<_, Obligation>("SELECT * FROM obligations WHERE id = $1")
        .bind(body.obligation_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Obligation not found".into()))?;

    // Tenant moze samo svoju obavezu da plati
    if auth.role == UserRole::Tenant && obligation.tenant_id != auth.user_id {
        return Err(AppError::Forbidden);
    }

    let payment = sqlx::query_as::<_, Payment>(
        r#"
        INSERT INTO payments (id, obligation_id, tenant_id, amount, payment_date, payment_method, proof_url, note)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(body.obligation_id)
    .bind(auth.user_id)
    .bind(body.amount)
    .bind(body.payment_date)
    .bind(&body.payment_method)
    .bind(&body.proof_url)
    .bind(&body.note)
    .fetch_one(&state.db)
    .await?;

    // Automatski update statusa obaveze
    let total_paid: f64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM payments WHERE obligation_id = $1",
    )
    .bind(body.obligation_id)
    .fetch_one(&state.db)
    .await?;

    let new_status = if total_paid >= obligation.amount {
        "PAID"
    } else {
        "PARTIALLY_PAID"
    };

    sqlx::query("UPDATE obligations SET status = $1, updated_at = NOW() WHERE id = $2")
        .bind(new_status)
        .bind(body.obligation_id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::to_value(payment).unwrap()))
}

async fn list_payments(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filters): Query<PaymentFilters>,
) -> AppResult<Json<serde_json::Value>> {
    let payments = if let Some(obligation_id) = filters.obligation_id {
        sqlx::query_as::<_, Payment>(
            "SELECT * FROM payments WHERE obligation_id = $1 ORDER BY payment_date DESC",
        )
        .bind(obligation_id)
        .fetch_all(&state.db)
        .await?
    } else {
        match auth.role {
            UserRole::SystemAdmin => {
                sqlx::query_as::<_, Payment>("SELECT * FROM payments ORDER BY payment_date DESC")
                    .fetch_all(&state.db)
                    .await?
            }
            _ => {
                sqlx::query_as::<_, Payment>(
                    "SELECT * FROM payments WHERE tenant_id = $1 ORDER BY payment_date DESC",
                )
                .bind(auth.user_id)
                .fetch_all(&state.db)
                .await?
            }
        }
    };

    Ok(Json(serde_json::to_value(payments).unwrap()))
}

async fn get_payment(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let payment = sqlx::query_as::<_, Payment>("SELECT * FROM payments WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Payment not found".into()))?;

    Ok(Json(serde_json::to_value(payment).unwrap()))
}

// ─── Contract Sync Handlers ───
// Frontend poziva ovo kada landlord kreira ugovor, da payments servis zna za ugovor

async fn register_contract(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<RegisterContractRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let payment_day = body.payment_day.unwrap_or(1).max(1).min(28);

    let contract = sqlx::query_as::<_, ContractSync>(
        r#"
        INSERT INTO contracts_cache (id, property_id, landlord_id, tenant_id, start_date, end_date, monthly_rent, status, payment_day, auto_generate)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'ACTIVE', $8, TRUE)
        ON CONFLICT (id) DO UPDATE SET
            status = 'ACTIVE',
            monthly_rent = EXCLUDED.monthly_rent,
            end_date = EXCLUDED.end_date,
            payment_day = EXCLUDED.payment_day,
            auto_generate = TRUE
        RETURNING *
        "#,
    )
    .bind(body.id)
    .bind(body.property_id)
    .bind(body.landlord_id)
    .bind(body.tenant_id)
    .bind(body.start_date)
    .bind(body.end_date)
    .bind(body.monthly_rent)
    .bind(payment_day)
    .fetch_one(&state.db)
    .await?;

    tracing::info!("Contract {} registered for auto-generation (day {})", contract.id, payment_day);

    Ok(Json(serde_json::to_value(contract).unwrap()))
}

async fn list_synced_contracts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let contracts = match auth.role {
        UserRole::Landlord => {
            sqlx::query_as::<_, ContractSync>(
                "SELECT * FROM contracts_cache WHERE landlord_id = $1 ORDER BY created_at DESC",
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
        UserRole::Tenant => {
            sqlx::query_as::<_, ContractSync>(
                "SELECT * FROM contracts_cache WHERE tenant_id = $1 ORDER BY created_at DESC",
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
        UserRole::SystemAdmin => {
            sqlx::query_as::<_, ContractSync>(
                "SELECT * FROM contracts_cache ORDER BY created_at DESC",
            )
            .fetch_all(&state.db)
            .await?
        }
    };

    Ok(Json(serde_json::to_value(contracts).unwrap()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateSyncedContractRequest {
    pub status: Option<String>,
    pub auto_generate: Option<bool>,
    pub payment_day: Option<i32>,
}

async fn update_synced_contract(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateSyncedContractRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let contract = sqlx::query_as::<_, ContractSync>(
        r#"
        UPDATE contracts_cache SET
            status = COALESCE($1, status),
            auto_generate = COALESCE($2, auto_generate),
            payment_day = COALESCE($3, payment_day)
        WHERE id = $4
        RETURNING *
        "#,
    )
    .bind(&body.status)
    .bind(body.auto_generate)
    .bind(body.payment_day)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Contract not found".into()))?;

    Ok(Json(serde_json::to_value(contract).unwrap()))
}
