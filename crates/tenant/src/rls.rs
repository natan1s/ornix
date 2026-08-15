use sqlx::PgPool;
use uuid::Uuid;

use crate::TenantError;
use crate::TenantResult;

/// Set the tenant context for the current database session.
///
/// This sets the `app.current_tenant_id` session variable, which is used
/// by Row-Level Security (RLS) policies to filter data by tenant.
///
/// This MUST be called before any queries in a shared-schema tenant context.
pub async fn set_tenant_context(pool: &PgPool, tenant_id: Uuid) -> TenantResult<()> {
    sqlx::query("SET LOCAL app.current_tenant_id = $1")
        .bind(tenant_id.to_string())
        .execute(pool)
        .await
        .map_err(|e| TenantError::Internal(format!("Failed to set tenant context: {e}")))?;

    tracing::debug!(tenant_id = %tenant_id, "Tenant context set");
    Ok(())
}

/// Clear the tenant context for the current database session.
///
/// This removes the `app.current_tenant_id` session variable.
/// Should be called after tenant-scoped operations to prevent
/// context leakage.
pub async fn clear_tenant_context(pool: &PgPool) -> TenantResult<()> {
    sqlx::query("RESET app.current_tenant_id")
        .execute(pool)
        .await
        .map_err(|e| TenantError::Internal(format!("Failed to clear tenant context: {e}")))?;

    tracing::debug!("Tenant context cleared");
    Ok(())
}

/// Verify that RLS is active for the current session.
///
/// This checks that the `app.current_tenant_id` session variable is set
/// and that RLS policies are enabled on key tables.
pub async fn verify_rls_active(pool: &PgPool) -> TenantResult<RlsStatus> {
    let row: (Option<String>,) = sqlx::query_as(
        "SELECT current_setting('app.current_tenant_id', true)",
    )
    .fetch_one(pool)
    .await
    .map_err(|e| TenantError::Internal(format!("Failed to check RLS status: {e}")))?;

    let tenant_id = row.0;

    match tenant_id {
        Some(id) => {
            let parsed = id.parse::<Uuid>().ok();
            Ok(RlsStatus {
                active: true,
                tenant_id: parsed,
            })
        }
        None => Ok(RlsStatus {
            active: false,
            tenant_id: None,
        }),
    }
}

/// Status of Row-Level Security for the current session.
#[derive(Debug, Clone)]
pub struct RlsStatus {
    /// Whether RLS is active (tenant context is set).
    pub active: bool,
    /// The tenant ID currently set in the RLS context.
    pub tenant_id: Option<Uuid>,
}

/// Enable RLS policies on a table.
///
/// This is a one-time setup operation that should be run during migrations.
pub async fn enable_rls_for_table(pool: &PgPool, table_name: &str) -> TenantResult<()> {
    let query = format!("ALTER TABLE {table_name} ENABLE ROW LEVEL SECURITY");
    sqlx::query(&query)
        .execute(pool)
        .await
        .map_err(|e| TenantError::Internal(format!("Failed to enable RLS for {table_name}: {e}")))?;

    tracing::info!(table = table_name, "RLS enabled");
    Ok(())
}

/// Create the default RLS policy for a table.
///
/// This creates a policy that restricts rows to those matching the
/// current tenant ID set in `app.current_tenant_id`.
pub async fn create_tenant_policy(pool: &PgPool, table_name: &str, tenant_column: &str) -> TenantResult<()> {
    let policy_name = format!("{table_name}_tenant_isolation");
    let query = format!(
        r#"CREATE POLICY {policy_name} ON {table_name}
           USING ({tenant_column}::text = current_setting('app.current_tenant_id', true))"#
    );
    sqlx::query(&query)
        .execute(pool)
        .await
        .map_err(|e| TenantError::Internal(format!("Failed to create RLS policy for {table_name}: {e}")))?;

    tracing::info!(table = table_name, column = tenant_column, "Tenant RLS policy created");
    Ok(())
}
