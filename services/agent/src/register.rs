use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::AgentConfig;

/// Node registration request sent to the control plane.
#[derive(Debug, Serialize)]
pub struct RegistrationRequest {
    /// The hostname of this node.
    pub hostname: String,
    /// The agent version.
    pub version: String,
    /// The platform (e.g., "linux/amd64").
    pub platform: String,
    /// The node's capabilities.
    pub capabilities: Vec<String>,
}

/// Node registration response from the control plane.
#[derive(Debug, Deserialize)]
pub struct RegistrationResponse {
    /// The assigned node ID.
    pub node_id: Uuid,
    /// The assigned tenant ID.
    pub tenant_id: Uuid,
    /// The API key for future requests.
    pub api_key: String,
    /// The desired state version.
    pub desired_version: String,
}

/// Register this node with the control plane.
///
/// This sends a registration request to the control plane and
/// receives the node ID and configuration. If registration fails,
/// the agent will retry with exponential backoff.
pub async fn register(config: &AgentConfig) -> Result<RegistrationResponse, RegistrationError> {
    let request = RegistrationRequest {
        hostname: config.hostname.clone(),
        version: config.agent_version.clone(),
        platform: platform_string(),
        capabilities: vec![
            "erp".to_string(),
            "files".to_string(),
            "deployments".to_string(),
        ],
    };

    tracing::info!(
        hostname = %request.hostname,
        version = %request.version,
        platform = %request.platform,
        "registering node with control plane"
    );

    let url = format!("{}/api/v1/nodes/register", config.control_plane_url);

    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| RegistrationError::NetworkError(e.to_string()))?;

    match response.status().as_u16() {
        200 | 201 => response
            .json::<RegistrationResponse>()
            .await
            .map_err(|e| RegistrationError::DeserializationError(e.to_string())),
        status => Err(RegistrationError::UnexpectedStatus(status)),
    }
}

/// Errors that can occur during registration.
#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
    /// A network error occurred.
    #[error("network error: {0}")]
    NetworkError(String),

    /// The server returned an unexpected status code.
    #[error("unexpected status: {0}")]
    UnexpectedStatus(u16),

    /// The response could not be deserialized.
    #[error("deserialization error: {0}")]
    DeserializationError(String),

    /// The control plane is not reachable.
    #[error("control plane unreachable: {0}")]
    Unreachable(String),
}

/// Get the current platform string.
fn platform_string() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    format!("{}/{}", os, arch)
}
