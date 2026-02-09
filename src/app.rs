use axum::{routing::{delete, get, post}, Router};
use axum::middleware;
use std::sync::Arc;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

use crate::{auth, config::Settings, files, metrics, routes};

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub db: sqlx::PgPool,
    pub metrics: metrics_exporter_prometheus::PrometheusHandle,
    pub storage: Arc<dyn crate::storage::StorageBackend>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health))
        .route("/metrics", get(metrics_handler))
        .route("/v1/auth/register", post(auth::register))
        .route("/v1/auth/login", post(auth::login))
        .route("/v1/keys", post(auth::create_api_key))
        .route("/v1/files", get(files::list_files).post(files::upload_file))
        .route("/v1/files/:id", get(files::download_private))
        .route("/v1/files/:id", delete(files::delete_file))
        .route("/v1/files/:id/meta", get(files::get_metadata))
        .route("/public/:id", get(files::download_public))
        .with_state(state)
        .layer(middleware::from_fn(metrics::request_metrics_middleware))
        .layer(SetRequestIdLayer::new(
            axum::http::header::HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::new(
            axum::http::header::HeaderName::from_static("x-request-id"),
        ))
        .layer(TraceLayer::new_for_http())
}

async fn metrics_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> String {
    state.metrics.render()
}
