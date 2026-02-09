use sqlx::{postgres::PgPoolOptions, Row};
use universal_file_storage::db::run_migrations;

fn database_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for tests (use docker-compose Postgres)")
}

#[tokio::test]
async fn migrations_apply_cleanly() {
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url())
        .await
        .expect("connect to postgres");

    run_migrations(&pool).await.expect("run migrations");

    let table_rows = sqlx::query(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(&pool)
    .await
    .expect("fetch tables");

    let table_names: std::collections::HashSet<String> = table_rows
        .into_iter()
        .map(|row| row.get::<String, _>("table_name"))
        .collect();

    for expected in ["users", "api_keys", "files", "audit_log"] {
        assert!(
            table_names.contains(expected),
            "expected table {expected} to exist"
        );
    }

    let file_columns = sqlx::query(
        "SELECT column_name FROM information_schema.columns WHERE table_name = 'files'",
    )
    .fetch_all(&pool)
    .await
    .expect("fetch file columns");

    let file_columns: std::collections::HashSet<String> = file_columns
        .into_iter()
        .map(|row| row.get::<String, _>("column_name"))
        .collect();

    assert!(file_columns.contains("is_public"));
}
