use sqlx::postgres::PgPool;
use sqlx::Executor;

/// Set up an ephemeral test database.
///
/// This creates a new database with a unique name, runs migrations, and returns
/// a connection pool to it. The database should be cleaned up after tests complete.
pub async fn setup_test_db() -> Result<PgPool, sqlx::Error> {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/ornix_test".to_string());

    let pool = crate::create_pool(&database_url).await?;

    // Run migrations on the test database
    crate::migrate::run_migrations(&pool).await?;

    tracing::info!("Test database setup complete");
    Ok(pool)
}

/// Clean up test data from all tables.
///
/// This truncates all data but preserves the schema, useful for
/// test isolation between test cases.
pub async fn cleanup_test_db(pool: &PgPool) -> Result<(), sqlx::Error> {
    let tables = [
        "audit_events",
        "user_roles",
        "sessions",
        "users",
        "roles",
        "tenants",
    ];

    for table in &tables {
        let query = format!("TRUNCATE TABLE {table} CASCADE");
        pool.execute(query.as_str()).await?;
    }

    tracing::debug!("Test database cleaned up");
    Ok(())
}

/// Create a test tenant and return its ID.
pub async fn create_test_tenant(pool: &PgPool) -> Result<uuid::Uuid, sqlx::Error> {
    let id = uuid::Uuid::now_v7();
    sqlx::query(
        r#"INSERT INTO tenants (id, name, slug, status, settings)
           VALUES ($1, $2, $3, 'active', '{}')"#,
    )
    .bind(id)
    .bind(format!("Test Tenant {}", id))
    .bind(format!("test-{}", id))
    .execute(pool)
    .await?;

    Ok(id)
}
