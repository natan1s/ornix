use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

/// Tenant context set by the tenant middleware.
///
/// After the auth middleware has extracted the `AuthIdentity`, the
/// tenant middleware resolves the full tenant context including
/// isolation level and schema information.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TenantContext {
    /// The tenant ID.
    pub tenant_id: Uuid,
    /// The tenant's slug (human-readable identifier).
    pub tenant_slug: String,
    /// The isolation level for this tenant.
    pub isolation_level: String,
    /// The schema name for the tenant (if using dedicated schema isolation).
    pub schema_name: Option<String>,
}

/// Axum middleware that resolves the tenant context from the authenticated identity.
///
/// This middleware should run after the auth middleware. It:
/// 1. Reads the `AuthIdentity` from request extensions.
/// 2. Resolves the full tenant context (in a real implementation, this would
///    query the database or a cache).
/// 3. Stores the `TenantContext` in request extensions.
///
/// If no `AuthIdentity` is present (unauthenticated request), the middleware
/// does nothing — tenant context will be unavailable for such requests.
pub async fn tenant_middleware(mut req: Request, next: Next) -> Response {
    // Check if we have an authenticated identity.
    if let Some(auth_identity) = req.extensions().get::<crate::middleware::auth::AuthIdentity>() {
        let tenant_id = auth_identity.tenant_id;

        // In a real implementation, this would:
        // 1. Query the tenant repository for the tenant's settings.
        // 2. Determine the isolation level (shared schema, dedicated schema, etc.).
        // 3. Set the schema search path for the database connection.
        //
        // For now, we create a default shared-schema tenant context.
        let tenant_context = TenantContext {
            tenant_id,
            tenant_slug: format!("tenant-{}", tenant_id),
            isolation_level: "shared_schema".to_string(),
            schema_name: None,
        };

        tracing::debug!(
            tenant_id = %tenant_context.tenant_id,
            isolation = %tenant_context.isolation_level,
            "resolved tenant context"
        );

        // Store the tenant context in request extensions.
        req.extensions_mut().insert(tenant_context);
    }

    next.run(req).await
}
