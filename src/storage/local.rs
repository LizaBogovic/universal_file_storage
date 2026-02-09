use std::path::{Path, PathBuf};

use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::error::AppError;
use axum::extract::multipart::Field;
use sha2::{Digest, Sha256};

pub struct StoredFile {
    pub storage_path: String,
    pub size_bytes: i64,
    pub checksum_sha256: String,
}

pub async fn store_file(
    root_dir: &str,
    owner_id: Uuid,
    file_id: Uuid,
    mut field: Field<'_>,
    max_bytes: u64,
) -> Result<StoredFile, AppError> {
    let owner_dir = Path::new(root_dir).join(owner_id.to_string());
    fs::create_dir_all(&owner_dir)
        .await
        .map_err(|_| AppError::internal())?;

    let file_path = owner_dir.join(file_id.to_string());
    let mut file = File::create(&file_path)
        .await
        .map_err(|_| AppError::internal())?;

    let mut written: u64 = 0;
    let mut hasher = Sha256::new();
    while let Some(chunk) = field.chunk().await.map_err(|_| AppError::bad_request("invalid multipart data"))? {
        written = written.saturating_add(chunk.len() as u64);
        if written > max_bytes {
            let _ = fs::remove_file(&file_path).await;
            return Err(AppError::bad_request("file too large"));
        }
        hasher.update(&chunk);
        file.write_all(&chunk).await.map_err(|_| AppError::internal())?;
    }

    if file.flush().await.is_err() {
        let _ = fs::remove_file(&file_path).await;
        return Err(AppError::internal());
    }

    let checksum_sha256 = hex::encode(hasher.finalize());

    Ok(StoredFile {
        storage_path: file_path.to_string_lossy().to_string(),
        size_bytes: written as i64,
        checksum_sha256,
    })
}

pub async fn load_file(storage_path: &str) -> Result<(File, PathBuf), AppError> {
    let path = PathBuf::from(storage_path);
    let file = File::open(&path)
        .await
        .map_err(|_| AppError::not_found("file not found"))?;
    Ok((file, path))
}
