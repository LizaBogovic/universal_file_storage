use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde::de::DeserializeOwned;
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

async fn json_response<T: DeserializeOwned>(response: axum::response::Response) -> T {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read response body");
    serde_json::from_slice(&bytes).expect("parse json response")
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
        storage: std::sync::Arc::new(LocalFsBackend {
            root_dir: temp_dir.path().to_string_lossy().to_string(),
        }),
    };

    build_router(state)
}

#[tokio::test]
async fn register_and_login_flow() {
    let app = setup_app().await;

    let register_body = json!({
        "email": "test@example.com",
        "password": "strong-password"
    });

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(register_body.to_string()))
                .unwrap(),
        )
        .await
        .expect("register request");

    assert_eq!(response.status(), StatusCode::CREATED);

    let register_json: serde_json::Value = json_response(response).await;
    let api_key = register_json
        .get("api_key")
        .and_then(|v| v.as_str())
        .expect("api_key in response");

    assert!(api_key.starts_with("ufs_"));
    println!("Api key: {}", api_key);

    let duplicate = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(register_body.to_string()))
                .unwrap(),
        )
        .await
        .expect("duplicate register request");

    assert_eq!(duplicate.status(), StatusCode::CONFLICT);

    let login_body = json!({
        "email": "test@example.com",
        "password": "strong-password"
    });

    let login = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(login_body.to_string()))
                .unwrap(),
        )
        .await
        .expect("login request");

    assert_eq!(login.status(), StatusCode::OK);
    println!("Login: {:?}", login);

    let login_json: serde_json::Value = json_response(login).await;
    let login_key = login_json
        .get("api_key")
        .and_then(|v| v.as_str())
        .expect("api_key in login response");

    assert!(login_key.starts_with("ufs_"));

    let bad_login_body = json!({
        "email": "test@example.com",
        "password": "wrong"
    });

    let bad_login = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(bad_login_body.to_string()))
                .unwrap(),
        )
        .await
        .expect("bad login request");

    assert_eq!(bad_login.status(), StatusCode::UNAUTHORIZED);

    let key_response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/keys")
                .header("x-api-key", api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("create api key");

    assert_eq!(key_response.status(), StatusCode::CREATED);

    let key_json: serde_json::Value = json_response(key_response).await;
    let new_key = key_json
        .get("api_key")
        .and_then(|v| v.as_str())
        .expect("api_key in key response");

    assert!(new_key.starts_with("ufs_"));
}
