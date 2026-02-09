use axum::{async_trait, extract::FromRequestParts, http::request::Parts};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;
use sqlx::Row;

#[derive(Debug, Clone, Copy)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
}

pub async fn issue_api_key(state: &AppState, user_id: Uuid) -> Result<String, AppError> {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);

    let secret = URL_SAFE_NO_PAD.encode(bytes);
    let api_key = format!("{}{}", state.settings.auth.api_key_prefix, secret);
    let hash = hash_api_key(&api_key);

    sqlx::query(
        "INSERT INTO api_keys (user_id, key_hash, prefix) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(&hash)
    .bind(&state.settings.auth.api_key_prefix)
    .execute(&state.db)
    .await
    .map_err(AppError::from)?;

    Ok(api_key)
}

pub fn hash_api_key(api_key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)
}

#[cfg(test)]
mod tests {
    use super::hash_api_key;

    #[test]
    fn hash_is_stable_and_hex() {
        let h1 = hash_api_key("ufs_test_key");
        let h2 = hash_api_key("ufs_test_key");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
        assert!(h1.chars().all(|c| c.is_ascii_hexdigit()));
    }
}

#[async_trait]
impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let header_value = parts
            .headers
            .get("x-api-key")
            .ok_or_else(|| AppError::unauthorized("missing api key"))?;

        let api_key = header_value
            .to_str()
            .map_err(|_| AppError::unauthorized("invalid api key"))?;

        let hash = hash_api_key(api_key);

        let record = sqlx::query(
            "SELECT user_id FROM api_keys WHERE key_hash = $1 AND revoked_at IS NULL",
        )
        .bind(&hash)
        .fetch_optional(&state.db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::unauthorized("invalid api key"))?;

        let _ = sqlx::query("UPDATE api_keys SET last_used_at = now() WHERE key_hash = $1")
        .bind(&hash)
        .execute(&state.db)
        .await;

        Ok(AuthenticatedUser {
            user_id: record.get("user_id"),
        })
    }
}
