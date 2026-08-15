pub mod context;
pub mod isolation;
pub mod resolver;
pub mod rls;

/// Error type for tenant operations.
#[derive(Debug, thiserror::Error)]
pub enum TenantError {
    #[error("Tenant not found: {0}")]
    NotFound(String),

    #[error("Tenant suspended: {0}")]
    Suspended(uuid::Uuid),

    #[error("Tenant context missing")]
    ContextMissing,

    #[error("RLS policy violation")]
    RlsViolation,

    #[error("Isolation level mismatch: expected {expected}, got {actual}")]
    IsolationMismatch { expected: String, actual: String },

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type for tenant operations.
pub type TenantResult<T> = Result<T, TenantError>;
