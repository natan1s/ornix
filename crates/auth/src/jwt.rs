use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AuthError;

/// JWT claims structure for Ornix authentication tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (user ID).
    pub sub: Uuid,
    /// Tenant ID.
    pub tenant_id: Uuid,
    /// Issuer.
    pub iss: String,
    /// Audience.
    pub aud: String,
    /// Issued at (Unix timestamp).
    pub iat: i64,
    /// Expiration time (Unix timestamp).
    pub exp: i64,
    /// JWT ID (unique token identifier).
    pub jti: Uuid,
    /// User roles.
    pub roles: Vec<String>,
    /// Device ID (if applicable).
    pub device_id: Option<String>,
}

/// JWT configuration for token generation and validation.
#[derive(Debug, Clone)]
pub struct JwtConfig {
    /// Secret key for HMAC-SHA256 signing.
    pub secret: String,
    /// Token issuer.
    pub issuer: String,
    /// Token audience.
    pub audience: String,
    /// Token lifetime in seconds.
    pub token_lifetime_secs: i64,
    /// Refresh token lifetime in seconds.
    pub refresh_lifetime_secs: i64,
}

/// Generate a new JWT token for the given user.
pub fn generate_token(
    config: &JwtConfig,
    user_id: Uuid,
    tenant_id: Uuid,
    roles: Vec<String>,
    device_id: Option<String>,
) -> Result<String, AuthError> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id,
        tenant_id,
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        iat: now.timestamp(),
        exp: now.timestamp() + config.token_lifetime_secs,
        jti: Uuid::now_v7(),
        roles,
        device_id,
    };

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|e| AuthError::InvalidToken(format!("Failed to encode token: {e}")))
}

/// Validate a JWT token and return the claims.
pub fn validate_token(config: &JwtConfig, token: &str) -> Result<Claims, AuthError> {
    let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    validation.set_issuer(&[&config.issuer]);
    validation.set_audience(&[&config.audience]);

    let token_data = jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(config.secret.as_bytes()),
        &validation,
    )
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
        _ => AuthError::InvalidToken(format!("Token validation failed: {e}")),
    })?;

    Ok(token_data.claims)
}

/// Generate a refresh token with extended lifetime.
pub fn generate_refresh_token(
    config: &JwtConfig,
    user_id: Uuid,
    tenant_id: Uuid,
) -> Result<String, AuthError> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id,
        tenant_id,
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        iat: now.timestamp(),
        exp: now.timestamp() + config.refresh_lifetime_secs,
        jti: Uuid::now_v7(),
        roles: vec![],
        device_id: None,
    };

    jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|e| AuthError::InvalidToken(format!("Failed to encode refresh token: {e}")))
}
