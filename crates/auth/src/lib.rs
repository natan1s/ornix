pub mod api_key;
pub mod device;
pub mod jwt;
pub mod middleware;
pub mod oidc;
pub mod session;

/// Error type for authentication operations.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Token expired")]
    TokenExpired,

    #[error("Invalid token: {0}")]
    InvalidToken(String),

    #[error("Session expired")]
    SessionExpired,

    #[error("Session revoked")]
    SessionRevoked,

    #[error("Insufficient permissions")]
    InsufficientPermissions,

    #[error("Device not registered")]
    DeviceNotRegistered,

    #[error("Device verification failed")]
    DeviceVerificationFailed,

    #[error("OIDC error: {0}")]
    OidcError(String),

    #[error("API key invalid")]
    ApiKeyInvalid,

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type for auth operations.
pub type AuthResult<T> = Result<T, AuthError>;
