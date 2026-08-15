use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Authentication middleware types for Axum integration.
///
/// These types are used as extractors in Axum handlers to require
/// authentication and provide the authenticated user's context.

/// The authenticated identity extracted from the request.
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
    /// Device certificate.
    DeviceCertificate,
}

/// Required permissions for a route.
#[derive(Debug, Clone)]
pub struct RequiredPermission {
    /// The module (e.g. "inventory", "accounting").
    pub module: String,
    /// The action (e.g. "read", "write", "admin").
    pub action: String,
}

impl RequiredPermission {
    pub fn new(module: &str, action: &str) -> Self {
        Self {
            module: module.to_string(),
            action: action.to_string(),
        }
    }
}

/// Error response returned when authentication fails.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthErrorBody {
    pub error: String,
    pub message: String,
}

impl AuthErrorBody {
    pub fn unauthorized(message: &str) -> Self {
        Self {
            error: "unauthorized".to_string(),
            message: message.to_string(),
        }
    }

    pub fn forbidden(message: &str) -> Self {
        Self {
            error: "forbidden".to_string(),
            message: message.to_string(),
        }
    }
}
