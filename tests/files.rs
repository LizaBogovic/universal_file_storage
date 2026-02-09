use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;
use universal_file_storage::app::{build_router, AppState};
use universal_file_storage::config::{DatabaseSettings, Settings, StorageSettings};
use universal_file_storage::db::{create_pool, run_migrations};
use universal_file_storage::metrics;
use universal_file_storage::storage::LocalFsBackend;

fn database_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for tests (use docker-compose Postgres)")
}

async fn setup_app(temp_dir: &str) -> axum::Router {
    let settings = Settings {
        database: DatabaseSettings {
            url: database_url(),
            max_connections: 5,
        },
        storage: StorageSettings {
            root_dir: temp_dir.to_string(),
            public_base_url: "http://localhost:8080/public".to_string(),
        },
        ..Settings::default()
    };

    let pool = create_pool(&settings).await.expect("create pool");
    run_migrations(&pool).await.expect("run migrations");

    sqlx::query("TRUNCATE api_keys, files, audit_log, users RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("truncate tables");

    let state = AppState {
        settings: std::sync::Arc::new(settings),
        db: pool,
        metrics: metrics::init_metrics(),
        storage: std::sync::Arc::new(LocalFsBackend {
            root_dir: temp_dir.to_string(),
        }),
    };

    build_router(state)
}

async fn register_and_get_key(app: &axum::Router) -> String {
    let body = json!({
        "email": "files@example.com",
        "password": "strong-password"
    });

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .expect("register request");

    assert_eq!(response.status(), StatusCode::CREATED);

    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("parse json");

    json.get("api_key")
        .and_then(|v| v.as_str())
        .expect("api key")
        .to_string()
}

fn build_multipart(body: &str, boundary: &str) -> String {
    format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"visibility\"\r\n\r\npublic\r\n\
--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"test.txt\"\r\nContent-Type: text/plain\r\n\r\n{body}\r\n\
--{boundary}--\r\n"
    )
}

#[tokio::test]
async fn upload_and_download_public_file() {
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let app = setup_app(temp_dir.path().to_string_lossy().as_ref()).await;
    let api_key = register_and_get_key(&app).await;

    let boundary = "BOUNDARY";
    let multipart_body = build_multipart("hello", boundary);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/files")
                .header("x-api-key", &api_key)
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(multipart_body))
                .unwrap(),
        )
        .await
        .expect("upload request");

    assert_eq!(response.status(), StatusCode::CREATED);

    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read response");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("parse json");

    let file_id = json
        .get("file_id")
        .and_then(|v| v.as_str())
        .expect("file_id");
    let checksum = json
        .get("checksum_sha256")
        .and_then(|v| v.as_str())
        .expect("checksum");

    assert_eq!(
        checksum,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );

    let public = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/public/{file_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("public download");

    assert_eq!(public.status(), StatusCode::OK);

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/files?limit=10")
                .header("x-api-key", &api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list files");

    assert_eq!(list.status(), StatusCode::OK);
    let bytes = to_bytes(list.into_body(), usize::MAX)
        .await
        .expect("read list");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("parse list");
    let first_id = json
        .get("items")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.get("file_id"))
        .and_then(|v| v.as_str())
        .expect("list file_id");
    assert_eq!(first_id, file_id);

    let meta = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/v1/files/{file_id}/meta"))
                .header("x-api-key", &api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("meta request");

    assert_eq!(meta.status(), StatusCode::OK);
}
