use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tenant context extracted from the authentication layer.
///
/// This is the primary way tenant information flows through the system.
/// It is set during authentication and propagated through the request lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantContext {
    /// The tenant ID for the current request.
    pub tenant_id: Uuid,
    /// The tenant's slug (human-readable identifier).
    pub tenant_slug: String,
    /// The isolation level for this tenant.
    pub isolation_level: crate::isolation::IsolationLevel,
    /// The schema name for the tenant (if using dedicated schema isolation).
    pub schema_name: Option<String>,
    /// The database name for the tenant (if using dedicated database isolation).
    pub database_name: Option<String>,
}

impl TenantContext {
    /// Create a new tenant context for a shared-schema tenant.
    pub fn new_shared(tenant_id: Uuid, tenant_slug: String) -> Self {
        Self {
            tenant_id,
            tenant_slug,
            isolation_level: crate::isolation::IsolationLevel::SharedSchema,
            schema_name: None,
            database_name: None,
        }
    }

    /// Create a new tenant context for a dedicated-schema tenant.
    pub fn new_dedicated_schema(
        tenant_id: Uuid,
        tenant_slug: String,
        schema_name: String,
    ) -> Self {
        Self {
            tenant_id,
            tenant_slug,
            isolation_level: crate::isolation::IsolationLevel::DedicatedSchema,
            schema_name: Some(schema_name),
            database_name: None,
        }
    }

    /// Create a new tenant context for a dedicated-database tenant.
    pub fn new_dedicated_database(
        tenant_id: Uuid,
        tenant_slug: String,
        database_name: String,
    ) -> Self {
        Self {
            tenant_id,
            tenant_slug,
            isolation_level: crate::isolation::IsolationLevel::DedicatedDatabase,
            schema_name: None,
            database_name: Some(database_name),
        }
    }

    /// Get the schema search path for this tenant context.
    pub fn schema_search_path(&self) -> String {
        match &self.schema_name {
            Some(schema) => format!("{schema}, public"),
            None => "public".to_string(),
        }
    }
}
