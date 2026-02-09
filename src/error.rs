use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("bad request: {0}")]
    BadRequest(&'static str),
    #[error("unauthorized: {0}")]
    Unauthorized(&'static str),
    #[error("forbidden: {0}")]
    Forbidden(&'static str),
    #[error("not found: {0}")]
    NotFound(&'static str),
    #[error("conflict: {0}")]
    Conflict(&'static str),
    #[error("internal error")]
    Internal,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
    message: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, "unauthorized", msg),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, "forbidden", msg),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", "internal error"),
        };
        let body = Json(ErrorBody { error: code, message });
        (status, body).into_response()
    }
}

impl AppError {
    pub fn bad_request(msg: &'static str) -> Self {
        Self::BadRequest(msg)
    }

    pub fn unauthorized(msg: &'static str) -> Self {
        Self::Unauthorized(msg)
    }

    pub fn forbidden(msg: &'static str) -> Self {
        Self::Forbidden(msg)
    }

    pub fn not_found(msg: &'static str) -> Self {
        Self::NotFound(msg)
    }

    pub fn conflict(msg: &'static str) -> Self {
        Self::Conflict(msg)
    }

    pub fn internal() -> Self {
        Self::Internal
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::Database(db_err) => {
                if db_err.code().as_deref() == Some("23505") {
                    return AppError::Conflict("resource already exists");
                }
            }
            _ => {}
        }
        tracing::error!(error = %err, "database error");
        AppError::Internal
    }
}
