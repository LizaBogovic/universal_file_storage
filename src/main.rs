use std::net::SocketAddr;
use std::sync::Arc;

use universal_file_storage::app::{build_router, AppState};
use universal_file_storage::config::Settings;
use universal_file_storage::db::{create_pool, run_migrations};
use universal_file_storage::metrics;
use universal_file_storage::storage::LocalFsBackend;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let settings = Settings::from_env()?;
    init_tracing();

    let db_pool = create_pool(&settings).await?;
    run_migrations(&db_pool).await?;
    let metrics_handle = metrics::init_metrics();

    let state = AppState {
        settings: Arc::new(settings.clone()),
        db: db_pool,
        metrics: metrics_handle,
        storage: Arc::new(LocalFsBackend {
            root_dir: settings.storage.root_dir.clone(),
        }),
    };

    let addr: SocketAddr = format!("{}:{}", settings.server.host, settings.server.port)
        .parse()
        .map_err(|err| anyhow::anyhow!("invalid bind address: {err}"))?;

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("listening on http://{addr}");
    axum::serve(listener, app).await?;

    Ok(())
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
}
