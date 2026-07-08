use axum::{
    extract::{Path, State},
    http::{header, StatusCode}, 
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use shared::{AppError, AppResult, AuthUser, UserRole};
use uuid::Uuid;
use validator::Validate;
use serde::{Deserialize, Serialize}; 
use crate::models::*;
use crate::pdf;
use crate::AppState;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
struct PublicUser {
    id: Uuid,
    first_name: String,
    last_name: String,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct PublicProperty {
    id: Uuid,
    name: String,
}
// ─── Property Routes ───

pub fn property_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_property).get(list_properties))
        .route("/{id}", get(get_property).put(update_property))
        .route("/internal/{id}", get(get_property_internal))   
}

pub fn contract_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_contract).get(list_contracts))
        .route("/{id}", get(get_contract))
        .route("/{id}/status", put(update_contract_status))
        .route("/{id}/pdf", get(download_contract_pdf))
}

// ─── Property Handlers ───

async fn create_property(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreatePropertyRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let property = sqlx::query_as::<_, Property>(
        r#"
        INSERT INTO properties (id, landlord_id, name, address, city, property_type, size_sqm, rooms, description, image_url)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(&body.name)
    .bind(&body.address)
    .bind(&body.city)
    .bind(&body.property_type)
    .bind(body.size_sqm)
    .bind(body.rooms)
    .bind(&body.description)
    .bind(&body.image_url)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(serde_json::to_value(property).unwrap()))
}

async fn list_properties(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let properties = match auth.role {
        UserRole::SystemAdmin => {
            sqlx::query_as::<_, Property>("SELECT * FROM properties ORDER BY created_at DESC")
                .fetch_all(&state.db)
                .await?
        }
        UserRole::Landlord => {
            sqlx::query_as::<_, Property>(
                "SELECT * FROM properties WHERE landlord_id = $1 ORDER BY created_at DESC",
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
        UserRole::Tenant => {
            sqlx::query_as::<_, Property>(
                r#"
                SELECT p.* FROM properties p
                INNER JOIN contracts c ON c.property_id = p.id
                WHERE c.tenant_id = $1 AND c.status = 'ACTIVE'
                ORDER BY p.created_at DESC
                "#,
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
    };

    Ok(Json(serde_json::to_value(properties).unwrap()))
}

async fn get_property(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let property = sqlx::query_as::<_, Property>("SELECT * FROM properties WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Property not found".into()))?;

    Ok(Json(serde_json::to_value(property).unwrap()))
}

async fn get_property_internal(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PublicProperty>, StatusCode> {
    let property = sqlx::query_as::<_, PublicProperty>(
        "SELECT id, name FROM properties WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(property))
}

async fn update_property(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePropertyRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let property = sqlx::query_as::<_, Property>(
        r#"
        UPDATE properties SET
            name = COALESCE($1, name),
            address = COALESCE($2, address),
            city = COALESCE($3, city),
            property_type = COALESCE($4, property_type),
            size_sqm = COALESCE($5, size_sqm),
            rooms = COALESCE($6, rooms),
            description = COALESCE($7, description),
            image_url = COALESCE($8, image_url),
            updated_at = NOW()
        WHERE id = $9 AND landlord_id = $10
        RETURNING *
        "#,
    )
    .bind(&body.name)
    .bind(&body.address)
    .bind(&body.city)
    .bind(&body.property_type)
    .bind(body.size_sqm)
    .bind(body.rooms)
    .bind(&body.description)
    .bind(&body.image_url)
    .bind(id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Property not found".into()))?;

    Ok(Json(serde_json::to_value(property).unwrap()))
}

// ─── Contract Handlers ───

async fn create_contract(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateContractRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if auth.role != UserRole::Landlord && auth.role != UserRole::SystemAdmin {
        return Err(AppError::Forbidden);
    }
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let property = sqlx::query_as::<_, Property>(
        "SELECT * FROM properties WHERE id = $1 AND landlord_id = $2",
    )
    .bind(body.property_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Property not found".into()))?;

    let contract = sqlx::query_as::<_, Contract>(
        r#"
        INSERT INTO contracts (id, property_id, landlord_id, tenant_id, start_date, end_date, monthly_rent, deposit, status, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'ACTIVE', $9)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(body.property_id)
    .bind(auth.user_id)
    .bind(body.tenant_id)
    .bind(body.start_date)
    .bind(body.end_date)
    .bind(body.monthly_rent)
    .bind(body.deposit)
    .bind(&body.notes)
    .fetch_one(&state.db)
    .await?;

    // ─── Email: novi ugovor kreiran ───
    let mut data = HashMap::new();
    data.insert("property_name".to_string(), property.name.clone());
    data.insert("start_date".to_string(), contract.start_date.to_string());
    data.insert("end_date".to_string(), contract.end_date.to_string());
    data.insert("monthly_rent".to_string(), format!("{:.0}", contract.monthly_rent));

    state.notifier.send_notification(
        "diirrektorr@gmail.com",
        Some("Direktor"),
        "CONTRACT_CREATED",
        data,
    ).await;

    Ok(Json(serde_json::to_value(contract).unwrap()))
}

async fn list_contracts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let contracts = match auth.role {
        UserRole::SystemAdmin => {
            sqlx::query_as::<_, Contract>("SELECT * FROM contracts ORDER BY created_at DESC")
                .fetch_all(&state.db)
                .await?
        }
        UserRole::Landlord => {
            sqlx::query_as::<_, Contract>(
                "SELECT * FROM contracts WHERE landlord_id = $1 ORDER BY created_at DESC",
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
        UserRole::Tenant => {
            sqlx::query_as::<_, Contract>(
                "SELECT * FROM contracts WHERE tenant_id = $1 ORDER BY created_at DESC",
            )
            .bind(auth.user_id)
            .fetch_all(&state.db)
            .await?
        }
    };

    Ok(Json(serde_json::to_value(contracts).unwrap()))
}

async fn get_contract(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let contract = sqlx::query_as::<_, Contract>("SELECT * FROM contracts WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Contract not found".into()))?;

    Ok(Json(serde_json::to_value(contract).unwrap()))
}

async fn update_contract_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateContractStatusRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let contract = sqlx::query_as::<_, Contract>(
        r#"
        UPDATE contracts SET status = $1, updated_at = NOW()
        WHERE id = $2 AND landlord_id = $3
        RETURNING *
        "#,
    )
    .bind(&body.status)
    .bind(id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Contract not found".into()))?;

    if body.status == "TERMINATED" {
        let property_name = sqlx::query_scalar::<_, String>(
            "SELECT name FROM properties WHERE id = $1",
        )
        .bind(contract.property_id)
        .fetch_optional(&state.db)
        .await?
        .unwrap_or_else(|| "nepoznata nekretnina".to_string());

        let mut data = HashMap::new();
        data.insert(
            "message".to_string(),
            format!(
                "Ugovor za nekretninu \"{}\" je raskinut (datum: {}).",
                property_name, contract.end_date
            ),
        );

        state.notifier.send_notification(
            "diirrektorr@gmail.com",
            Some("Direktor"),
            "GENERAL_MESSAGE",
            data,
        ).await;
    }

    Ok(Json(serde_json::to_value(contract).unwrap()))
}

async fn get_user_name(state: &AppState, user_id: Uuid) -> String {
    let url = format!("{}/api/auth/internal/users/{}", state.auth_service_url, user_id);

    match state.http_client.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => {
            match resp.json::<PublicUser>().await {
                Ok(user) => format!("{} {}", user.first_name, user.last_name),
                Err(e) => {
                    eprintln!("Failed to parse user response: {:?}", e);
                    format!("Nepoznat korisnik ({})", &user_id.to_string()[..8])
                }
            }
        }
        Ok(resp) => {
            eprintln!("Auth service returned status: {}", resp.status());
            format!("Nepoznat korisnik ({})", &user_id.to_string()[..8])
        }
        Err(e) => {
            eprintln!("Failed to reach auth service: {:?}", e);
            format!("Nepoznat korisnik ({})", &user_id.to_string()[..8])
        }
    }
}
// ─── PDF Download ───

async fn download_contract_pdf(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let contract = sqlx::query_as::<_, Contract>("SELECT * FROM contracts WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Contract not found".into()))?;

    let property = sqlx::query_as::<_, Property>("SELECT * FROM properties WHERE id = $1")
        .bind(contract.property_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Property not found".into()))?;

    let landlord = get_user_name(&state, contract.landlord_id).await;
    let tenant = get_user_name(&state, contract.tenant_id).await;

    let landlord_name = format!("Stanodavac ({})", landlord);
    let tenant_name = format!("Podstanar ({})", tenant);

    let pdf_data = pdf::ContractPdfData {
        contract_id: contract.id.to_string(),
        landlord_name,
        tenant_name,
        property_name: property.name.clone(),
        property_address: property.address.clone(),
        property_city: property.city.clone(),
        start_date: contract.start_date.to_string(),
        end_date: contract.end_date.to_string(),
        monthly_rent: contract.monthly_rent,
        deposit: contract.deposit,
        notes: contract.notes.clone(),
        created_at: contract.created_at.format("%d.%m.%Y").to_string(),
    };

    let pdf_bytes = pdf::generate_contract_pdf(&pdf_data)
        .map_err(|e| AppError::Internal(format!("PDF generation failed: {}", e)))?;

    let filename = format!("ugovor-{}.pdf", &contract.id.to_string()[..8]);

    let content_disposition = format!("attachment; filename=\"{}\"", filename);

    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (header::CONTENT_DISPOSITION, content_disposition),
        ],
        pdf_bytes,
    ))
}
