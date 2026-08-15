use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ApiError;

/// Authenticated identity extracted from the request.
///
/// This extractor requires a valid JWT in the `Authorization` header.
/// If the token is missing or invalid, the request is rejected with 401.
#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// The method used to authenticate the request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    /// JWT bearer token.
    Jwt,
    /// Session cookie.
    Session,
    /// API key header.
    ApiKey,
    /// OIDC access token.
    Oidc,
}

/// Tenant context extracted from the authenticated identity.
///
/// This extractor requires that `AuthIdentity` has already been set
/// (typically by the auth middleware). It resolves the full tenant
/// context including isolation level and schema information.
#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// A request ID for tracing and correlating requests across services.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestId(pub String);

impl RequestId {
    /// Generate a new unique request ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7().to_string())
    }

    /// Get the inner string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ─── Axum Extractor Implementations ─────────────────────────────────────────

impl<S> FromRequestParts<S> for AuthIdentity
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract the Authorization header.
        let auth_identity = parts
            .extensions
            .get::<AuthIdentity>()
            .cloned()
            .ok_or_else(|| {
                ApiError::Unauthorized("missing authentication credentials".to_string())
            })?;

        Ok(auth_identity)
    }
}

impl<S> FromRequestParts<S> for TenantContext
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // The tenant context is set by the tenant middleware after auth.
        let tenant_ctx = parts.extensions.get::<TenantContext>().cloned().ok_or_else(
            || ApiError::TenantError("tenant context not available".to_string()),
        )?;

        Ok(tenant_ctx)
    }
}

impl<S> FromRequestParts<S> for RequestId
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // The request ID is set by the request ID middleware.
        let request_id = parts
            .extensions
            .get::<RequestId>()
            .cloned()
            .unwrap_or_else(RequestId::new);

        Ok(request_id)
    }
}

/// Extract the bearer token from the Authorization header.
pub fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let auth_header = headers.get("authorization")?;
    let value = auth_header.to_str().ok()?;
    if value.starts_with("Bearer ") {
        Some(&value[7..])
    } else {
        None
    }
}

/// Extract the API key from the X-API-Key header.
pub fn extract_api_key(headers: &HeaderMap) -> Option<&str> {
    headers.get("x-api-key").and_then(|v| v.to_str().ok())
}
