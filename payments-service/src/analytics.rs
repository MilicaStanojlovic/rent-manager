use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use chrono::Datelike;
use shared::{AppError, AppResult, AuthUser, UserRole};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/overview", get(get_overview))
        .route("/monthly", get(get_monthly_breakdown))
        .route("/by-property", get(get_by_property))
        .route("/overdue-report", get(get_overdue_report))
        .route("/payment-methods", get(get_payment_methods))
}

// ─── DTOs ───

#[derive(Debug, Serialize)]
pub struct AnalyticsOverview {
    pub total_contracts: i64,
    pub active_contracts: i64,
    pub total_obligations: i64,
    pub total_revenue: f64,
    pub collected_revenue: f64,
    pub outstanding_amount: f64,
    pub collection_rate: f64,  // procenat naplaćenog
    pub overdue_count: i64,
    pub overdue_amount: f64,
    pub total_payments: i64,
    pub avg_payment_amount: f64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MonthlyBreakdown {
    pub year: i32,
    pub month: i32,
    pub total_obligations: i64,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub overdue_count: i64,
    pub payment_count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PropertyAnalytics {
    pub contract_id: uuid::Uuid,
    pub total_obligations: i64,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub overdue_count: i64,
    pub collection_rate: f64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OverdueItem {
    pub id: uuid::Uuid,
    pub contract_id: uuid::Uuid,
    pub tenant_id: uuid::Uuid,
    pub amount: f64,
    pub due_date: chrono::NaiveDate,
    pub days_overdue: i32,
    pub obligation_type: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PaymentMethodStat {
    pub payment_method: Option<String>,
    pub count: i64,
    pub total_amount: f64,
}

#[derive(Debug, Deserialize)]
pub struct AnalyticsFilters {
    pub year: Option<i32>,
}

// ─── Handlers ───

async fn get_overview(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let filter_col = match auth.role {
        UserRole::Landlord => Some("landlord_id"),
        _ => None,
    };

    let overview = if let Some(col) = filter_col {
        let q = format!(
            r#"
            SELECT
                (SELECT COUNT(*) FROM contracts_cache WHERE {} = $1) as total_contracts,
                (SELECT COUNT(*) FROM contracts_cache WHERE {} = $1 AND status = 'ACTIVE') as active_contracts,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_revenue,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as collected,
                COALESCE(SUM(CASE WHEN status != 'PAID' THEN amount ELSE 0 END), 0) as outstanding,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                COALESCE(SUM(CASE WHEN status = 'OVERDUE' THEN amount ELSE 0 END), 0) as overdue_amount,
                (SELECT COUNT(*) FROM payments WHERE tenant_id = $1 OR obligation_id IN (SELECT id FROM obligations WHERE {} = $1)) as total_payments,
                COALESCE((SELECT AVG(amount) FROM payments WHERE obligation_id IN (SELECT id FROM obligations WHERE {} = $1)), 0) as avg_payment
            FROM obligations WHERE {} = $1
            "#,
            col, col, col, col, col
        );

        sqlx::query_as::<_, (i64, i64, i64, f64, f64, f64, i64, f64, i64, f64)>(&q)
            .bind(auth.user_id)
            .fetch_one(&state.db)
            .await?
    } else {
        sqlx::query_as::<_, (i64, i64, i64, f64, f64, f64, i64, f64, i64, f64)>(
            r#"
            SELECT
                (SELECT COUNT(*) FROM contracts_cache) as total_contracts,
                (SELECT COUNT(*) FROM contracts_cache WHERE status = 'ACTIVE') as active_contracts,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_revenue,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as collected,
                COALESCE(SUM(CASE WHEN status != 'PAID' THEN amount ELSE 0 END), 0) as outstanding,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                COALESCE(SUM(CASE WHEN status = 'OVERDUE' THEN amount ELSE 0 END), 0) as overdue_amount,
                (SELECT COUNT(*) FROM payments) as total_payments,
                COALESCE((SELECT AVG(amount) FROM payments), 0) as avg_payment
            FROM obligations
            "#,
        )
        .fetch_one(&state.db)
        .await?
    };

    let total_revenue = overview.3;
    let collected = overview.4;
    let collection_rate = if total_revenue > 0.0 { (collected / total_revenue) * 100.0 } else { 0.0 };

    let result = AnalyticsOverview {
        total_contracts: overview.0,
        active_contracts: overview.1,
        total_obligations: overview.2,
        total_revenue,
        collected_revenue: collected,
        outstanding_amount: overview.5,
        collection_rate,
        overdue_count: overview.6,
        overdue_amount: overview.7,
        total_payments: overview.8,
        avg_payment_amount: overview.9,
    };

    Ok(Json(serde_json::to_value(result).unwrap()))
}

async fn get_monthly_breakdown(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filters): Query<AnalyticsFilters>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let year = filters.year.unwrap_or_else(|| chrono::Utc::now().naive_utc().date().year());

    let data = if auth.role == UserRole::Landlord {
        sqlx::query_as::<_, MonthlyBreakdown>(
            r#"
            SELECT
                EXTRACT(YEAR FROM due_date)::INT as year,
                EXTRACT(MONTH FROM due_date)::INT as month,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_amount,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid_amount,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                COALESCE((SELECT COUNT(*) FROM payments p WHERE p.obligation_id = ANY(ARRAY_AGG(obligations.id))), 0) as payment_count
            FROM obligations
            WHERE landlord_id = $1 AND EXTRACT(YEAR FROM due_date) = $2
            GROUP BY year, month
            ORDER BY year, month
            "#,
        )
        .bind(auth.user_id)
        .bind(year)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, MonthlyBreakdown>(
            r#"
            SELECT
                EXTRACT(YEAR FROM due_date)::INT as year,
                EXTRACT(MONTH FROM due_date)::INT as month,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_amount,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid_amount,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                0::BIGINT as payment_count
            FROM obligations
            WHERE EXTRACT(YEAR FROM due_date) = $1
            GROUP BY year, month
            ORDER BY year, month
            "#,
        )
        .bind(year)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(serde_json::to_value(data).unwrap()))
}

async fn get_by_property(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let data = if auth.role == UserRole::Landlord {
        sqlx::query_as::<_, PropertyAnalytics>(
            r#"
            SELECT
                contract_id,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_amount,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid_amount,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                CASE WHEN SUM(amount) > 0
                    THEN (SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END) / SUM(amount)) * 100
                    ELSE 0 END as collection_rate
            FROM obligations
            WHERE landlord_id = $1
            GROUP BY contract_id
            ORDER BY total_amount DESC
            "#,
        )
        .bind(auth.user_id)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, PropertyAnalytics>(
            r#"
            SELECT
                contract_id,
                COUNT(*) as total_obligations,
                COALESCE(SUM(amount), 0) as total_amount,
                COALESCE(SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END), 0) as paid_amount,
                COUNT(CASE WHEN status = 'OVERDUE' THEN 1 END) as overdue_count,
                CASE WHEN SUM(amount) > 0
                    THEN (SUM(CASE WHEN status = 'PAID' THEN amount ELSE 0 END) / SUM(amount)) * 100
                    ELSE 0 END as collection_rate
            FROM obligations
            GROUP BY contract_id
            ORDER BY total_amount DESC
            "#,
        )
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(serde_json::to_value(data).unwrap()))
}

async fn get_overdue_report(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let data = if auth.role == UserRole::Landlord {
        sqlx::query_as::<_, OverdueItem>(
            r#"
            SELECT id, contract_id, tenant_id, amount, due_date, obligation_type,
                   (CURRENT_DATE - due_date)::INT as days_overdue
            FROM obligations
            WHERE status = 'OVERDUE' AND landlord_id = $1
            ORDER BY days_overdue DESC
            "#,
        )
        .bind(auth.user_id)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, OverdueItem>(
            r#"
            SELECT id, contract_id, tenant_id, amount, due_date, obligation_type,
                   (CURRENT_DATE - due_date)::INT as days_overdue
            FROM obligations
            WHERE status = 'OVERDUE'
            ORDER BY days_overdue DESC
            "#,
        )
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(serde_json::to_value(data).unwrap()))
}

async fn get_payment_methods(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }

    let data = sqlx::query_as::<_, PaymentMethodStat>(
        r#"
        SELECT payment_method, COUNT(*) as count, COALESCE(SUM(amount), 0) as total_amount
        FROM payments
        GROUP BY payment_method
        ORDER BY total_amount DESC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(data).unwrap()))
}
