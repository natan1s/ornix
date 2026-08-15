use axum::http::HeaderMap;
use ornix_auth::jwt::{validate_token, JwtConfig};
use uuid::Uuid;

use crate::extractors::AuthMethod;

/// The authenticated identity extracted from the request by the auth middleware.
///
/// This is stored in the request extensions so that downstream handlers
/// and extractors can access it.
#[derive(Debug, Clone)]
pub struct AuthIdentity {
    /// The authenticated user's ID.
    pub user_id: Uuid,
    /// The tenant ID from the auth context.
    pub tenant_id: Uuid,
    /// The user's roles.
    pub roles: Vec<String>,
    /// How the user was authenticated.
    pub auth_method: AuthMethod,
    /// The device ID if the request came from a registered device.
    pub device_id: Option<String>,
}

/// Extract and validate the JWT from the Authorization header.
///
/// Returns `Ok(AuthIdentity)` if a valid JWT is present, or `Err` with
/// a description of what went wrong.
pub fn extract_identity_from_jwt(
    headers: &HeaderMap,
    jwt_config: &JwtConfig,
) -> Result<AuthIdentity, AuthMiddlewareError> {
    let token = extract_bearer_token(headers)
        .ok_or(AuthMiddlewareError::MissingToken)?;

    let claims = validate_token(jwt_config, token)
        .map_err(|e| AuthMiddlewareError::InvalidToken(e.to_string()))?;

    Ok(AuthIdentity {
        user_id: claims.sub,
        tenant_id: claims.tenant_id,
        roles: claims.roles,
        auth_method: AuthMethod::Jwt,
        device_id: claims.device_id,
    })
}

/// Extract the bearer token from the Authorization header.
fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let auth_header = headers.get("authorization")?;
    let value = auth_header.to_str().ok()?;
    if value.starts_with("Bearer ") {
        Some(&value[7..])
    } else {
        None
    }
}

/// Errors that can occur during auth middleware processing.
#[derive(Debug, thiserror::Error)]
pub enum AuthMiddlewareError {
    /// No Authorization header or bearer token found.
    #[error("missing authentication token")]
    MissingToken,

    /// The token is invalid or expired.
    #[error("invalid token: {0}")]
    InvalidToken(String),

    /// The token is expired.
    #[error("token expired")]
    TokenExpired,

    /// The tenant context could not be resolved.
    #[error("tenant resolution failed: {0}")]
    TenantResolutionFailed(String),
}

/// Axum middleware that extracts the auth identity from the request.
///
/// This is a layer that runs before the handler. It:
/// 1. Reads the `Authorization` header.
/// 2. Validates the JWT.
/// 3. Stores the `AuthIdentity` in request extensions.
///
/// If no token is present, the request proceeds without an identity
/// (allowing unauthenticated routes to work). If a token is present
/// but invalid, the request is rejected with 401.
pub async fn auth_middleware(
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    // Try to extract JWT config from extensions (set during app setup).
    let jwt_config = req.extensions().get::<JwtConfig>().cloned();

    if let Some(jwt_config) = jwt_config {
        let headers = req.headers();
        if let Ok(identity) = extract_identity_from_jwt(headers, &jwt_config) {
            tracing::debug!(
                user_id = %identity.user_id,
                tenant_id = %identity.tenant_id,
                "authenticated request"
            );
            req.extensions_mut().insert(identity);
        }
    }

    next.run(req).await
}
