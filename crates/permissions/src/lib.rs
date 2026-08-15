pub mod cache;
pub mod evaluator;
pub mod model;

/// Error type for permission operations.
#[derive(Debug, thiserror::Error)]
pub enum PermissionError {
    #[error("Permission denied: {0}")]
    Denied(String),

    #[error("User not found: {0}")]
    UserNotFound(uuid::Uuid),

    #[error("Role not found: {0}")]
    RoleNotFound(String),

    #[error("Evaluation error: {0}")]
    EvaluationError(String),

    #[error("Cache error: {0}")]
    CacheError(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type for permission operations.
pub type PermissionResult<T> = Result<T, PermissionError>;
