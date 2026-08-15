use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AuthError;
use crate::AuthResult;

/// API key authentication handler.
pub struct ApiKeyAuth {
    /// Expected header name for the API key (default: "X-API-Key").
    pub header_name: String,
}

impl ApiKeyAuth {
    /// Create a new API key authenticator.
    pub fn new() -> Self {
        Self {
            header_name: "X-API-Key".to_string(),
        }
    }

    /// Validate an API key string.
    ///
    /// The key format is: `ornix_<tenant_id>_<random_secret>`.
    /// Returns the tenant ID extracted from the key.
    pub fn validate_api_key(&self, api_key: &str) -> AuthResult<ApiKeyInfo> {
        let parts: Vec<&str> = api_key.split('_').collect();
        if parts.len() != 3 || parts[0] != "ornix" {
            return Err(AuthError::ApiKeyInvalid);
        }

        let tenant_id = parts[1]
            .parse::<Uuid>()
            .map_err(|_| AuthError::ApiKeyInvalid)?;

        let secret = parts[2];
        if secret.len() < 32 {
            return Err(AuthError::ApiKeyInvalid);
        }

        // In production, this would look up the key in the database
        // and verify the hash. This is a structural stub.
        Ok(ApiKeyInfo {
            tenant_id,
            key_prefix: format!("ornix_{}_", parts[1]),
            is_valid: true,
        })
    }

    /// Generate a new API key for a tenant.
    /// In production, this would store the hashed key in the database.
    pub fn generate_api_key(&self, tenant_id: Uuid) -> ApiKeyResult {
        let secret = Self::generate_secret();
        let full_key = format!("ornix_{tenant_id}_{secret}");

        ApiKeyResult {
            full_key,
            key_prefix: format!("ornix_{tenant_id}_"),
            tenant_id,
        }
    }

    fn generate_secret() -> String {
        // In production, use a cryptographically secure random generator.
        // This is a placeholder stub.
        use std::fmt::Write;
        let mut result = String::with_capacity(32);
        for i in 0..32 {
            write!(result, "{:02x}", i).unwrap();
        }
        result
    }
}

impl Default for ApiKeyAuth {
    fn default() -> Self {
        Self::new()
    }
}

/// Information extracted from a validated API key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyInfo {
    pub tenant_id: Uuid,
    pub key_prefix: String,
    pub is_valid: bool,
}

/// Result of generating a new API key.
#[derive(Debug, Clone)]
pub struct ApiKeyResult {
    pub full_key: String,
    pub key_prefix: String,
    pub tenant_id: Uuid,
}
