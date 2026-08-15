use serde::{Deserialize, Serialize};

/// The isolation level determines how tenant data is separated.
///
/// - **SharedSchema**: All tenants share the same database schema, with
///   Row-Level Security (RLS) policies enforcing isolation. This is the
///   most cost-effective approach and is suitable for most tenants.
///
/// - **DedicatedSchema**: Each tenant gets its own PostgreSQL schema
///   within the same database. Provides stronger isolation while still
///   sharing database resources.
///
/// - **DedicatedDatabase**: Each tenant gets its own PostgreSQL database.
///   Maximum isolation for enterprise customers with strict compliance
///   requirements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationLevel {
    /// Shared schema with RLS policies.
    SharedSchema,
    /// Dedicated PostgreSQL schema per tenant.
    DedicatedSchema,
    /// Dedicated PostgreSQL database per tenant.
    DedicatedDatabase,
}

impl IsolationLevel {
    /// Returns the human-readable name of this isolation level.
    pub fn label(&self) -> &'static str {
        match self {
            Self::SharedSchema => "Shared Schema (RLS)",
            Self::DedicatedSchema => "Dedicated Schema",
            Self::DedicatedDatabase => "Dedicated Database",
        }
    }

    /// Returns true if this isolation level uses Row-Level Security.
    pub fn uses_rls(&self) -> bool {
        matches!(self, Self::SharedSchema)
    }

    /// Returns the schema name for a tenant at this isolation level.
    pub fn schema_name(&self, tenant_slug: &str) -> Option<String> {
        match self {
            Self::SharedSchema => None,
            Self::DedicatedSchema => Some(format!("tenant_{tenant_slug}")),
            Self::DedicatedDatabase => None,
        }
    }

    /// Parse an isolation level from a string.
    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "shared_schema" | "shared" => Some(Self::SharedSchema),
            "dedicated_schema" | "schema" => Some(Self::DedicatedSchema),
            "dedicated_database" | "database" => Some(Self::DedicatedDatabase),
            _ => None,
        }
    }
}

impl Default for IsolationLevel {
    fn default() -> Self {
        Self::SharedSchema
    }
}

impl std::fmt::Display for IsolationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SharedSchema => write!(f, "shared_schema"),
            Self::DedicatedSchema => write!(f, "dedicated_schema"),
            Self::DedicatedDatabase => write!(f, "dedicated_database"),
        }
    }
}
