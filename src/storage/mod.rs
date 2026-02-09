mod local;

use async_trait::async_trait;
use tokio::fs::File;
use uuid::Uuid;

use crate::error::AppError;

pub use local::{load_file, store_file, StoredFile};

#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn store(
        &self,
        owner_id: Uuid,
        file_id: Uuid,
        field: axum::extract::multipart::Field<'_>,
        max_bytes: u64,
    ) -> Result<StoredFile, AppError>;

    async fn load(&self, storage_path: &str) -> Result<File, AppError>;
}

pub struct LocalFsBackend {
    pub root_dir: String,
}

#[async_trait]
impl StorageBackend for LocalFsBackend {
    async fn store(
        &self,
        owner_id: Uuid,
        file_id: Uuid,
        field: axum::extract::multipart::Field<'_>,
        max_bytes: u64,
    ) -> Result<StoredFile, AppError> {
        local::store_file(&self.root_dir, owner_id, file_id, field, max_bytes).await
    }

    async fn load(&self, storage_path: &str) -> Result<File, AppError> {
        let (file, _path) = local::load_file(storage_path).await?;
        Ok(file)
    }
}
