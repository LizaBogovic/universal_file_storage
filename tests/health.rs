use axum::http::{Request, StatusCode};
use tower::ServiceExt;
use universal_file_storage::app::{build_router, AppState};
use universal_file_storage::config::{DatabaseSettings, Settings};
use universal_file_storage::metrics;
use universal_file_storage::storage::LocalFsBackend;

fn database_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for tests (use docker-compose Postgres)")
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let settings = Settings {
        database: DatabaseSettings {
            url: database_url(),
            max_connections: 2,
        },
        ..Settings::default()
    };

    let pool = universal_file_storage::db::create_pool(&settings)
        .await
        .expect("create pool");

    let temp_dir = tempfile::tempdir().expect("temp dir");
    let state = AppState {
        settings: std::sync::Arc::new(settings),
        db: pool,
        metrics: metrics::init_metrics(),
        storage: std::sync::Arc::new(LocalFsBackend {
            root_dir: temp_dir.path().to_string_lossy().to_string(),
        }),
    };

    let app = build_router(state);
    let response = app
        .oneshot(Request::builder().uri("/health").body(axum::body::Body::empty()).unwrap())
        .await
        .expect("health request");

    assert_eq!(response.status(), StatusCode::OK);
}
