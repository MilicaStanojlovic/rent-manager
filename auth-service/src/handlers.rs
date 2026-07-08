use axum::{extract::{Path, Query, State}, routing::{get, post}, Json, Router};
use axum::http::StatusCode;
use serde::Deserialize;
use shared::{AppError, AppResult, AuthUser, Claims};
use uuid::Uuid;
use validator::Validate;

use crate::models::*;
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/tenants", get(list_tenants))
        .route("/users", get(list_users))
        .route("/users/{id}", get(get_user))
        .route("/internal/users/{id}", get(get_user_by_id))
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> AppResult<Json<serde_json::Value>> {
    body.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Proveri da li email već postoji
    let exists = sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
        .bind(&body.email)
        .fetch_one(&state.db)
        .await?;

    if exists {
        return Err(AppError::Conflict("Email already registered".into()));
    }

    let password_hash = bcrypt::hash(&body.password, 12)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, email, password_hash, first_name, last_name, role, phone)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&body.email)
    .bind(&password_hash)
    .bind(&body.first_name)
    .bind(&body.last_name)
    .bind(body.role.to_string())
    .bind(&body.phone)
    .fetch_one(&state.db)
    .await?;

    let role = match user.role.as_str() {
        "TENANT" => shared::UserRole::Tenant,
        "SYSTEM_ADMIN" => shared::UserRole::SystemAdmin,
        _ => shared::UserRole::Landlord,
    };

    let token = Claims::new(user.id, user.email.clone(), role, &state.jwt_secret)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let response = AuthResponse {
        token,
        user: user.into(),
    };

    Ok(Json(serde_json::to_value(response).unwrap()))
}

async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(&body.email)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::Unauthorized)?;

    if !user.is_active {
        return Err(AppError::Forbidden);
    }

    let valid = bcrypt::verify(&body.password, &user.password_hash)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !valid {
        return Err(AppError::Unauthorized);
    }

    let role = match user.role.as_str() {
        "TENANT" => shared::UserRole::Tenant,
        "SYSTEM_ADMIN" => shared::UserRole::SystemAdmin,
        _ => shared::UserRole::Landlord,
    };

    let token = Claims::new(user.id, user.email.clone(), role, &state.jwt_secret)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let response = AuthResponse {
        token,
        user: user.into(),
    };

    Ok(Json(serde_json::to_value(response).unwrap()))
}

async fn get_user_by_id(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<PublicUser>, StatusCode> {
    let user = sqlx::query_as::<_, PublicUser>(
        "SELECT id, first_name, last_name FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

async fn me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(auth_user.user_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("User not found".into()))?;

    let response: UserResponse = user.into();
    Ok(Json(serde_json::to_value(response).unwrap()))
}

#[derive(Debug, Deserialize)]
pub struct UserSearchQuery {
    pub search: Option<String>,
    pub role: Option<String>,
}

async fn list_tenants(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<UserSearchQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let users = if let Some(ref search) = query.search {
        let pattern = format!("%{}%", search.to_lowercase());
        sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE role = 'TENANT' AND is_active = TRUE AND (LOWER(first_name) LIKE $1 OR LOWER(last_name) LIKE $1 OR LOWER(email) LIKE $1) ORDER BY first_name, last_name",
        )
        .bind(&pattern)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE role = 'TENANT' AND is_active = TRUE ORDER BY first_name, last_name",
        )
        .fetch_all(&state.db)
        .await?
    };

    let response: Vec<UserResponse> = users.into_iter().map(|u| u.into()).collect();
    Ok(Json(serde_json::to_value(response).unwrap()))
}

async fn list_users(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<UserSearchQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let users = if let Some(ref role) = query.role {
        sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE role = $1 AND is_active = TRUE ORDER BY first_name, last_name",
        )
        .bind(role)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE is_active = TRUE ORDER BY first_name, last_name",
        )
        .fetch_all(&state.db)
        .await?
    };

    let response: Vec<UserResponse> = users.into_iter().map(|u| u.into()).collect();
    Ok(Json(serde_json::to_value(response).unwrap()))
}

async fn get_user(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("User not found".into()))?;

    let response: UserResponse = user.into();
    Ok(Json(serde_json::to_value(response).unwrap()))
}
