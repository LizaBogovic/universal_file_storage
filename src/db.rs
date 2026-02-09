use sqlx::{postgres::PgPoolOptions, PgPool};

use crate::config::Settings;

pub async fn create_pool(settings: &Settings) -> anyhow::Result<PgPool> {
    if settings.database.url.trim().is_empty() {
        return Err(anyhow::anyhow!(
            "database.url is required (set DATABASE_URL)"
        ));
    }

    let pool = PgPoolOptions::new()
        .max_connections(settings.database.max_connections)
        .connect(&settings.database.url)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::migrate!().run(pool).await?;
    Ok(())
}
