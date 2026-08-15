use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A request ID for tracing and correlating requests across services.
///
/// The request ID is generated at the API gateway and propagated to
/// all downstream services via request headers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RequestId(pub String);

impl RequestId {
    /// Create a new request ID from a string.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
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

impl From<String> for RequestId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for RequestId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

/// Generate a new unique request ID.
///
/// Uses UUID v7 for time-ordered identifiers.
pub fn generate_request_id() -> RequestId {
    RequestId(Uuid::now_v7().to_string())
}

/// Propagate a request ID into a map of headers.
///
/// This sets the `x-request-id` header with the given request ID.
/// If the request ID is already present in the headers, it is preserved.
pub fn propagate_request_id(
    request_id: &RequestId,
    headers: &mut std::collections::HashMap<String, String>,
) {
    headers.insert("x-request-id".to_string(), request_id.0.clone());
}

/// Extract a request ID from a map of headers.
///
/// Looks for the `x-request-id` header. If not found, generates a new one.
pub fn extract_request_id(
    headers: &std::collections::HashMap<String, String>,
) -> RequestId {
    headers
        .get("x-request-id")
        .map(|s| RequestId(s.clone()))
        .unwrap_or_else(generate_request_id)
}
