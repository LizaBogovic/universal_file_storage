use uuid::Uuid;

use crate::error::AppError;

pub async fn log_action(
    db: &sqlx::PgPool,
    user_id: Option<Uuid>,
    action: &str,
    target_id: Option<Uuid>,
    ip: Option<String>,
    user_agent: Option<String>,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, target_id, ip, user_agent) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(action)
    .bind(target_id)
    .bind(ip)
    .bind(user_agent)
    .execute(db)
    .await
    .map_err(AppError::from)?;

    Ok(())
}

pub fn extract_ip(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-for")
        .or_else(|| headers.get("x-real-ip"))
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(',').next().unwrap_or(value).trim().to_string())
}

pub fn extract_user_agent(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::{extract_ip, extract_user_agent};
    use axum::http::{header::USER_AGENT, HeaderMap, HeaderValue};

    #[test]
    fn extracts_ip_from_forwarded_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("203.0.113.10, 70.41.3.18"),
        );
        assert_eq!(extract_ip(&headers).as_deref(), Some("203.0.113.10"));
    }

    #[test]
    fn extracts_user_agent() {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static("TestAgent/1.0"));
        assert_eq!(extract_user_agent(&headers).as_deref(), Some("TestAgent/1.0"));
    }
}
