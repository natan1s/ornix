use sqlx::postgres::PgPool;
use sqlx::migrate::Migrator;
use std::path::Path;

/// Path to the migrations directory relative to the project root.
pub const MIGRATIONS_PATH: &str = "./database/migrations";

/// Run all pending database migrations.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    tracing::info!("Running database migrations from {}", MIGRATIONS_PATH);
    let migrator = Migrator::new(Path::new(MIGRATIONS_PATH)).await?;
    migrator.run(pool).await?;
    tracing::info!("Database migrations completed successfully");
    Ok(())
}

/// Run migrations from a specific path.
pub async fn run_migrations_from(
    pool: &PgPool,
    path: &str,
) -> Result<(), sqlx::migrate::MigrateError> {
    tracing::info!("Running database migrations from {}", path);
    let migrator = Migrator::new(Path::new(path)).await?;
    migrator.run(pool).await?;
    tracing::info!("Database migrations completed successfully");
    Ok(())
}
