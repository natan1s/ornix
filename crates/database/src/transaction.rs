use sqlx::postgres::PgPool;
use sqlx::Postgres;
use thiserror::Error;

/// Error type for transaction operations.
#[derive(Debug, Error)]
pub enum TransactionError {
    #[error("Transaction failed: {0}")]
    Failed(#[source] sqlx::Error),
    #[error("Transaction rolled back")]
    RolledBack,
}

/// Execute a closure within a database transaction.
///
/// If the closure returns `Ok`, the transaction is committed.
/// If the closure returns `Err`, the transaction is rolled back.
///
/// # Example
/// ```ignore
/// let result = with_transaction(&pool, |tx| Box::pin(async move {
///     sqlx::query("INSERT INTO users (id) VALUES ($1)")
///         .bind(user_id)
///         .execute(&mut *tx)
///         .await?;
///     Ok(())
/// })).await?;
/// ```
pub async fn with_transaction<F, T, E>(
    pool: &PgPool,
    f: F,
) -> Result<T, TransactionError>
where
    F: for<'a> FnOnce(
        &'a mut sqlx::Transaction<'_, Postgres>,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<T, E>> + Send + 'a>,
    >,
    E: Into<TransactionError> + Send,
{
    let mut tx = pool
        .begin()
        .await
        .map_err(TransactionError::Failed)?;

    let result = f(&mut tx).await.map_err(Into::into)?;

    tx.commit().await.map_err(TransactionError::Failed)?;

    Ok(result)
}

/// Execute a closure within a read-only transaction.
pub async fn with_read_transaction<F, T, E>(
    pool: &PgPool,
    f: F,
) -> Result<T, TransactionError>
where
    F: for<'a> FnOnce(
        &'a mut sqlx::Transaction<'_, Postgres>,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<T, E>> + Send + 'a>,
    >,
    E: Into<TransactionError> + Send,
{
    let mut tx = pool
        .begin()
        .await
        .map_err(TransactionError::Failed)?;

    // Set transaction to read-only
    sqlx::query("SET TRANSACTION READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(TransactionError::Failed)?;

    let result = f(&mut tx).await.map_err(Into::into)?;

    tx.commit().await.map_err(TransactionError::Failed)?;

    Ok(result)
}
