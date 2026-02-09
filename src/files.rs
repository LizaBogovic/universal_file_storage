use axum::body::Body;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::HeaderMap;
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::Json;
use serde::{Deserialize, Serialize};
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::app::AppState;
use crate::auth::AuthenticatedUser;
use crate::audit::{extract_ip, extract_user_agent, log_action};
use crate::error::AppError;
use crate::pagination::{decode_cursor, encode_cursor, Cursor};
use sqlx::Row;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

#[derive(Debug, Deserialize)]
pub struct UploadQuery {
    pub visibility: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub file_id: Uuid,
    pub filename: String,
    pub mime: String,
    pub size_bytes: i64,
    pub checksum_sha256: String,
    pub is_public: bool,
    pub public_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FileMetadata {
    pub file_id: Uuid,
    pub filename: String,
    pub mime: String,
    pub size_bytes: i64,
    pub checksum_sha256: Option<String>,
    pub is_public: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub items: Vec<FileMetadata>,
    pub next_cursor: Option<String>,
}

pub async fn upload_file(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<UploadResponse>), AppError> {
    let file_id = Uuid::new_v4();
    let mut stored = None;
    let mut filename = None;
    let mut mime = None;
    let mut visibility: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request("invalid multipart"))?
    {
        let name = field.name().unwrap_or("");
        if name == "file" {
            if stored.is_some() {
                return Err(AppError::bad_request("only one file is allowed"));
            }
            filename = field.file_name().map(|v| v.to_string());
            mime = field.content_type().map(|v| v.to_string());
            let stored_file = state
                .storage
                .store(
                    user_id,
                    file_id,
                    field,
                    state.settings.limits.max_upload_bytes,
                )
                .await?;
            stored = Some(stored_file);
        } else if name == "visibility" {
            let value = field
                .text()
                .await
                .map_err(|_| AppError::bad_request("invalid visibility"))?;
            visibility = Some(value);
        }
    }

    let stored = stored.ok_or_else(|| AppError::bad_request("file field is required"))?;
    let filename = filename.unwrap_or_else(|| "file".to_string());
    let mime = mime.unwrap_or_else(|| "application/octet-stream".to_string());

    let is_public = match visibility.as_deref() {
        Some("public") => true,
        Some("private") | None => false,
        Some(_) => return Err(AppError::bad_request("invalid visibility")),
    };

    sqlx::query(
        "INSERT INTO files (id, owner_id, storage_path, filename, mime, size_bytes, checksum_sha256, is_public) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(file_id)
    .bind(user_id)
    .bind(&stored.storage_path)
    .bind(&filename)
    .bind(&mime)
    .bind(stored.size_bytes)
    .bind(&stored.checksum_sha256)
    .bind(is_public)
    .execute(&state.db)
    .await
    .map_err(AppError::from)?;

    log_action(
        &state.db,
        Some(user_id),
        "file.upload",
        Some(file_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    let public_url = if is_public {
        Some(format!("{}/{}", state.settings.storage.public_base_url, file_id))
    } else {
        None
    };

    Ok((
        StatusCode::CREATED,
        Json(UploadResponse {
            file_id,
            filename,
            mime,
            size_bytes: stored.size_bytes,
            checksum_sha256: stored.checksum_sha256.clone(),
            is_public,
            public_url,
        }),
    ))
}

pub async fn download_private(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(file_id): Path<Uuid>,
) -> Result<Response, AppError> {
    let record = sqlx::query(
        "SELECT storage_path, mime, owner_id FROM files WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?
    .ok_or_else(|| AppError::not_found("file not found"))?;

    let owner_id: Uuid = record.get("owner_id");
    if owner_id != user_id {
        return Err(AppError::forbidden("access denied"));
    }

    log_action(
        &state.db,
        Some(user_id),
        "file.download.private",
        Some(file_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    let storage_path: String = record.get("storage_path");
    let mime: String = record.get("mime");
    stream_file(&state, storage_path, mime).await
}

pub async fn download_public(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(file_id): Path<Uuid>,
) -> Result<Response, AppError> {
    let record = sqlx::query(
        "SELECT storage_path, mime FROM files WHERE id = $1 AND deleted_at IS NULL AND is_public = true",
    )
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?
    .ok_or_else(|| AppError::not_found("file not found"))?;

    log_action(
        &state.db,
        None,
        "file.download.public",
        Some(file_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    let storage_path: String = record.get("storage_path");
    let mime: String = record.get("mime");
    stream_file(&state, storage_path, mime).await
}

pub async fn delete_file(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(file_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let record = sqlx::query(
        "SELECT owner_id FROM files WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?
    .ok_or_else(|| AppError::not_found("file not found"))?;

    let owner_id: Uuid = record.get("owner_id");
    if owner_id != user_id {
        return Err(AppError::forbidden("access denied"));
    }

    sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
    .bind(file_id)
    .execute(&state.db)
    .await
    .map_err(AppError::from)?;

    log_action(
        &state.db,
        Some(user_id),
        "file.delete",
        Some(file_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_metadata(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(file_id): Path<Uuid>,
) -> Result<Json<FileMetadata>, AppError> {
    let record = sqlx::query(
        "SELECT id, owner_id, filename, mime, size_bytes, checksum_sha256, is_public, created_at \
         FROM files WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .map_err(AppError::from)?
    .ok_or_else(|| AppError::not_found("file not found"))?;

    let owner_id: Uuid = record.get("owner_id");
    if owner_id != user_id {
        return Err(AppError::forbidden("access denied"));
    }

    let created_at: OffsetDateTime = record.get("created_at");
    let created_at = created_at.format(&Rfc3339).unwrap_or_default();

    log_action(
        &state.db,
        Some(user_id),
        "file.meta",
        Some(file_id),
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    Ok(Json(FileMetadata {
        file_id: record.get("id"),
        filename: record.get("filename"),
        mime: record.get("mime"),
        size_bytes: record.get("size_bytes"),
        checksum_sha256: record.get("checksum_sha256"),
        is_public: record.get("is_public"),
        created_at,
    }))
}

pub async fn list_files(
    AuthenticatedUser { user_id }: AuthenticatedUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<ListResponse>, AppError> {
    let mut limit = query.limit.unwrap_or(50).min(200);
    if limit == 0 {
        limit = 1;
    }

    let rows = if let Some(cursor) = query.cursor.as_deref() {
        let cursor = decode_cursor(cursor).ok_or_else(|| AppError::bad_request("invalid cursor"))?;
        sqlx::query(
            "SELECT id, filename, mime, size_bytes, checksum_sha256, is_public, created_at \
             FROM files \
             WHERE owner_id = $1 AND deleted_at IS NULL AND (created_at, id) < ($2, $3) \
             ORDER BY created_at DESC, id DESC \
             LIMIT $4",
        )
        .bind(user_id)
        .bind(cursor.created_at)
        .bind(cursor.id)
        .bind(limit as i64)
        .fetch_all(&state.db)
        .await
        .map_err(AppError::from)?
    } else {
        sqlx::query(
            "SELECT id, filename, mime, size_bytes, checksum_sha256, is_public, created_at \
             FROM files \
             WHERE owner_id = $1 AND deleted_at IS NULL \
             ORDER BY created_at DESC, id DESC \
             LIMIT $2",
        )
        .bind(user_id)
        .bind(limit as i64)
        .fetch_all(&state.db)
        .await
        .map_err(AppError::from)?
    };

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        let created_at: OffsetDateTime = row.get("created_at");
        let created_at = created_at.format(&Rfc3339).unwrap_or_default();
        items.push(FileMetadata {
            file_id: row.get("id"),
            filename: row.get("filename"),
            mime: row.get("mime"),
            size_bytes: row.get("size_bytes"),
            checksum_sha256: row.get("checksum_sha256"),
            is_public: row.get("is_public"),
            created_at,
        });
    }

    let next_cursor = if rows.len() == limit as usize {
        let last = rows.last().unwrap();
        let cursor = Cursor {
            created_at: last.get("created_at"),
            id: last.get("id"),
        };
        Some(encode_cursor(cursor))
    } else {
        None
    };

    log_action(
        &state.db,
        Some(user_id),
        "file.list",
        None,
        extract_ip(&headers),
        extract_user_agent(&headers),
    )
    .await?;

    Ok(Json(ListResponse { items, next_cursor }))
}

async fn stream_file(
    state: &AppState,
    storage_path: String,
    mime: String,
) -> Result<Response, AppError> {
    let file = state.storage.load(&storage_path).await?;
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut response = Response::new(body);
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        mime.parse().unwrap_or_else(|_| header::HeaderValue::from_static("application/octet-stream")),
    );

    Ok(response)
}
