use serde::{Deserialize, Serialize};

/// Standard API error returned by the Ornix API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    /// The error code.
    pub code: ErrorCode,
    /// A human-readable error message.
    pub message: String,
    /// Additional error details.
    pub details: Option<serde_json::Value>,
}

impl ApiError {
    /// Create a new API error.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    /// Add additional details to the error.
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

/// Error codes used across the Ornix API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    // ── General ──
    /// The requested resource was not found.
    NotFound,
    /// The request was unauthorized (missing or invalid credentials).
    Unauthorized,
    /// The authenticated user does not have permission.
    Forbidden,
    /// The request failed validation.
    ValidationError,
    /// A conflict occurred (e.g., duplicate resource).
    Conflict,
    /// An internal server error occurred.
    InternalError,

    // ── Tenant ──
    /// The request violated tenant isolation rules.
    TenantIsolationViolation,
    /// The tenant was not found.
    TenantNotFound,

    // ── Rate Limiting ──
    /// The client has been rate-limited.
    RateLimited,

    // ── File / Storage ──
    /// The uploaded file is too large.
    FileTooLarge,
    /// The requested file was not found.
    FileNotFound,
    /// The tenant's storage quota has been exceeded.
    QuotaExceeded,
    /// The file type is not allowed.
    FileForbidden,

    // ── Auth ──
    /// The token has expired.
    TokenExpired,
    /// The token is invalid.
    TokenInvalid,
    /// The MFA code is required.
    MfaRequired,

    // ── Sync ──
    /// A sync conflict was detected.
    SyncConflict,
    /// The device is not registered.
    DeviceNotRegistered,

    // ── Deployment ──
    /// The deployment is already in progress.
    DeploymentInProgress,
    /// The deployment failed.
    DeploymentFailed,

    // ── Registry ──
    /// The artifact signature verification failed.
    ArtifactVerificationFailed,
    /// The release was not found.
    ReleaseNotFound,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorCode::NotFound => write!(f, "not_found"),
            ErrorCode::Unauthorized => write!(f, "unauthorized"),
            ErrorCode::Forbidden => write!(f, "forbidden"),
            ErrorCode::ValidationError => write!(f, "validation_error"),
            ErrorCode::Conflict => write!(f, "conflict"),
            ErrorCode::InternalError => write!(f, "internal_error"),
            ErrorCode::TenantIsolationViolation => write!(f, "tenant_isolation_violation"),
            ErrorCode::TenantNotFound => write!(f, "tenant_not_found"),
            ErrorCode::RateLimited => write!(f, "rate_limited"),
            ErrorCode::FileTooLarge => write!(f, "file_too_large"),
            ErrorCode::FileNotFound => write!(f, "file_not_found"),
            ErrorCode::QuotaExceeded => write!(f, "quota_exceeded"),
            ErrorCode::FileForbidden => write!(f, "file_forbidden"),
            ErrorCode::TokenExpired => write!(f, "token_expired"),
            ErrorCode::TokenInvalid => write!(f, "token_invalid"),
            ErrorCode::MfaRequired => write!(f, "mfa_required"),
            ErrorCode::SyncConflict => write!(f, "sync_conflict"),
            ErrorCode::DeviceNotRegistered => write!(f, "device_not_registered"),
            ErrorCode::DeploymentInProgress => write!(f, "deployment_in_progress"),
            ErrorCode::DeploymentFailed => write!(f, "deployment_failed"),
            ErrorCode::ArtifactVerificationFailed => write!(f, "artifact_verification_failed"),
            ErrorCode::ReleaseNotFound => write!(f, "release_not_found"),
        }
    }
}

/// The error body returned in an API response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorBody {
    /// The error code.
    pub code: ErrorCode,
    /// A human-readable error message.
    pub message: String,
    /// Additional error details (field-level validation errors, etc.).
    pub details: Option<serde_json::Value>,
}

impl ErrorBody {
    /// Create a new error body.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    /// Create a not found error.
    pub fn not_found(resource: &str) -> Self {
        Self::new(ErrorCode::NotFound, format!("{} not found", resource))
    }

    /// Create an unauthorized error.
    pub fn unauthorized() -> Self {
        Self::new(ErrorCode::Unauthorized, "authentication required")
    }

    /// Create a forbidden error.
    pub fn forbidden() -> Self {
        Self::new(ErrorCode::Forbidden, "insufficient permissions")
    }

    /// Create a validation error.
    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::ValidationError, message)
    }

    /// Create a tenant isolation violation error.
    pub fn tenant_isolation_violation() -> Self {
        Self::new(
            ErrorCode::TenantIsolationViolation,
            "tenant isolation violation",
        )
    }

    /// Create a file too large error.
    pub fn file_too_large(max_size: u64) -> Self {
        Self::new(
            ErrorCode::FileTooLarge,
            format!("file exceeds maximum size of {} bytes", max_size),
        )
    }

    /// Create a quota exceeded error.
    pub fn quota_exceeded() -> Self {
        Self::new(ErrorCode::QuotaExceeded, "storage quota exceeded")
    }
}

impl From<ApiError> for ErrorBody {
    fn from(err: ApiError) -> Self {
        Self {
            code: err.code,
            message: err.message,
            details: err.details,
        }
    }
}
