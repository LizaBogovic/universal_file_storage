mod api_key;
mod password;

use axum::{extract::State, http::HeaderMap, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::api_key::issue_api_key;
use crate::auth::password::{hash_password, verify_password};
use crate::audit::{extract_ip, extract_user_agent, log_action};
use crate::error::AppError;
use crate::validators::{validate_email, validate_password};
use sqlx::Row;

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub user_id: Uuid,
    pub api_key: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user_id: Uuid,
    pub api_key: String,
}

#[derive(Debug, Serialize)]
pub struct ApiKeyResponse {
    pub api_key: String,
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<RegisterResponse>), AppError> {
    if payload.email.trim().is_empty() || payload.password.trim().is_empty() {
        return Err(AppError::bad_request("email and password required"));
    }
    if !validate_email(&payload.email) {
        return Err(AppError::bad_request("invalid email"));
    }
    if !validate_password(&payload.password) {
        return Err(AppError::bad_request("password too short"));
    }

    let password_hash = hash_password(&payload.password)?;

    let user_id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO users (email, password_hash) \
         VALUES ($1, $2) \
         ON CONFLICT (lower(email)) DO NOTHING \
         RETURNING id",
    )
    .bind(&payload.email)
    .bind(&password_hash)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?;

    let user_id = match user_id {
        Some(id) => id,
        None => return Err(AppError::conflict("email already registered")),
    };

    log_action(
        &state.db,
        Some(user_id),
        "user.register",
        Some(user_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    let api_key = issue_api_key(&state, user_id).await?;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse { user_id, api_key }),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    if payload.email.trim().is_empty() || payload.password.trim().is_empty() {
        return Err(AppError::bad_request("email and password required"));
    }
    if !validate_email(&payload.email) {
        return Err(AppError::bad_request("invalid email"));
    }

    let record = sqlx::query(
        "SELECT id, password_hash FROM users WHERE lower(email) = lower($1)",
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?
    .ok_or_else(|| AppError::unauthorized("invalid credentials"))?;

    let user_id: Uuid = record.get("id");
    let password_hash: String = record.get("password_hash");

    verify_password(&payload.password, &password_hash)?;

    log_action(
        &state.db,
        Some(user_id),
        "user.login",
        Some(user_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    let api_key = issue_api_key(&state, user_id).await?;

    Ok(Json(LoginResponse {
        user_id,
        api_key,
    }))
}

pub async fn create_api_key(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<ApiKeyResponse>), AppError> {
    let api_key = issue_api_key(&state, user_id).await?;

    log_action(
        &state.db,
        Some(user_id),
        "key.create",
        None,
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(ApiKeyResponse { api_key })))
}

pub use api_key::AuthenticatedUser;
