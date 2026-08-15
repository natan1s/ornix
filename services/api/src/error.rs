use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;

/// API error type that can be converted into HTTP responses.
#[derive(Debug, Error)]
pub enum ApiError {
    /// The requested resource was not found.
    #[error("not found: {0}")]
    NotFound(String),

    /// The request was unauthorized.
    #[error("unauthorized: {0}")]
    Unauthorized(String),

    /// The authenticated user lacks permission.
    #[error("forbidden: {0}")]
    Forbidden(String),

    /// The request failed validation.
    #[error("validation error: {0}")]
    Validation(String),

    /// A conflict occurred (e.g. duplicate resource).
    #[error("conflict: {0}")]
    Conflict(String),

    /// An internal server error occurred.
    #[error("internal error: {0}")]
    Internal(String),

    /// The tenant context is missing or invalid.
    #[error("tenant error: {0}")]
    TenantError(String),

    /// Authentication error from the auth crate.
    #[error("auth error: {0}")]
    AuthError(#[from] ornix_auth::AuthError),

    /// Tenant error from the tenant crate.
    #[error("tenant error: {0}")]
    TenantModuleError(#[from] ornix_tenant::TenantError),
}

/// The JSON body returned for error responses.
#[derive(Debug, Serialize)]
struct ErrorBody {
    success: bool,
    error: ErrorDetail,
}

#[derive(Debug, Serialize)]
struct ErrorDetail {
    code: String,
    message: String,
}

impl ApiError {
    /// Get the HTTP status code for this error.
    pub fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApiError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ApiError::Conflict(_) => StatusCode::CONFLICT,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::TenantError(_) => StatusCode::FORBIDDEN,
            ApiError::AuthError(ref e) => match e {
                ornix_auth::AuthError::InvalidCredentials
                | ornix_auth::AuthError::TokenExpired
                | ornix_auth::AuthError::InvalidToken(_) => StatusCode::UNAUTHORIZED,
                ornix_auth::AuthError::InsufficientPermissions => StatusCode::FORBIDDEN,
                _ => StatusCode::UNAUTHORIZED,
            },
            ApiError::TenantModuleError(ref e) => match e {
                ornix_tenant::TenantError::NotFound(_) => StatusCode::NOT_FOUND,
                ornix_tenant::TenantError::ContextMissing => StatusCode::UNAUTHORIZED,
                ornix_tenant::TenantError::RlsViolation => StatusCode::FORBIDDEN,
                _ => StatusCode::FORBIDDEN,
            },
        }
    }

    /// Get the error code string.
    pub fn error_code(&self) -> &'static str {
        match self {
            ApiError::NotFound(_) => "not_found",
            ApiError::Unauthorized(_) => "unauthorized",
            ApiError::Forbidden(_) => "forbidden",
            ApiError::Validation(_) => "validation_error",
            ApiError::Conflict(_) => "conflict",
            ApiError::Internal(_) => "internal_error",
            ApiError::TenantError(_) => "tenant_error",
            ApiError::AuthError(_) => "auth_error",
            ApiError::TenantModuleError(_) => "tenant_error",
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let body = ErrorBody {
            success: false,
            error: ErrorDetail {
                code: self.error_code().to_string(),
                message: self.to_string(),
            },
        };

        tracing::warn!(
            status = %status,
            error_code = self.error_code(),
            message = %self,
            "request error"
        );

        (status, axum::Json(body)).into_response()
    }
}

/// Convert `validator::ValidationErrors` into `ApiError`.
impl From<validator::ValidationErrors> for ApiError {
    fn from(err: validator::ValidationErrors) -> Self {
        ApiError::Validation(err.to_string())
    }
}
