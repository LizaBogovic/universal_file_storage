use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;
use universal_file_storage::app::{build_router, AppState};
use universal_file_storage::config::{DatabaseSettings, Settings};
use universal_file_storage::db::{create_pool, run_migrations};
use universal_file_storage::metrics;
use universal_file_storage::storage::LocalFsBackend;

fn database_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for tests (use docker-compose Postgres)")
}

async fn setup_app() -> axum::Router {
    let settings = Settings {
        database: DatabaseSettings {
            url: database_url(),
            max_connections: 5,
        },
        ..Settings::default()
    };

    let pool = create_pool(&settings).await.expect("create pool");
    run_migrations(&pool).await.expect("run migrations");

    sqlx::query("TRUNCATE api_keys, files, audit_log, users RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("truncate tables");

    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = AppState {
        settings: std::sync::Arc::new(settings),
        db: pool,
        metrics: metrics::init_metrics(),
        storage: std::sync::Arc::new(LocalFsBackend{
            root_dir: temp_dir.path().to_string_lossy().to_string(),
        }),
    };

    build_router(state)
}

#[tokio::test]
async fn rejects_missing_api_key() {
    let app = setup_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/keys")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rejects_invalid_api_key() {
    let app = setup_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/keys")
                .header("x-api-key", "ufs_invalid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rejects_private_download_without_key() {
    let app = setup_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/files/00000000-0000-0000-0000-000000000000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rejects_upload_without_key() {
    let app = setup_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/files")
                .header("content-type", "application/json")
                .body(Body::from(json!({"file": "x"}).to_string()))
                .unwrap(),
        )
        .await
        .expect("request");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
