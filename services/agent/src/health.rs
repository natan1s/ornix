use serde::{Deserialize, Serialize};

use crate::config::AgentConfig;

/// Health report sent to the control plane.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    /// The current state of the agent.
    pub state: String,
    /// The current version running on the agent.
    pub version: String,
    /// The hostname of the node.
    pub hostname: String,
    /// System metrics.
    pub metrics: SystemMetrics,
    /// The timestamp of this report.
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// System metrics included in the health report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    /// CPU usage percentage (0-100).
    pub cpu_usage_percent: f64,
    /// Memory usage percentage (0-100).
    pub memory_usage_percent: f64,
    /// Disk usage percentage (0-100).
    pub disk_usage_percent: f64,
    /// Number of active connections.
    pub active_connections: u64,
    /// Uptime in seconds.
    pub uptime_secs: u64,
}

/// Send a health report to the control plane.
pub async fn send_health_report(
    config: &AgentConfig,
    agent_state: &crate::state::AgentState,
) -> Result<(), HealthReportError> {
    let report = HealthReport {
        state: agent_state.state.to_string(),
        version: config.agent_version.clone(),
        hostname: config.hostname.clone(),
        metrics: SystemMetrics {
            cpu_usage_percent: 0.0,   // TODO: Read from system
            memory_usage_percent: 0.0, // TODO: Read from system
            disk_usage_percent: 0.0,   // TODO: Read from system
            active_connections: 0,     // TODO: Read from system
            uptime_secs: agent_state.uptime_secs(),
        },
        timestamp: chrono::Utc::now(),
    };

    tracing::debug!(
        state = %report.state,
        version = %report.version,
        "sending health report"
    );

    let url = format!(
        "{}/api/v1/nodes/{}/health",
        config.control_plane_url,
        agent_state.node_id.unwrap_or_default()
    );

    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .json(&report)
        .send()
        .await
        .map_err(|e| HealthReportError::NetworkError(e.to_string()))?;

    if !response.status().is_success() {
        tracing::warn!(
            status = response.status().as_u16(),
            "health report submission failed"
        );
    }

    Ok(())
}

/// Errors that can occur during health reporting.
#[derive(Debug, thiserror::Error)]
pub enum HealthReportError {
    /// A network error occurred.
    #[error("network error: {0}")]
    NetworkError(String),

    /// The server returned an unexpected status.
    #[error("unexpected status: {0}")]
    UnexpectedStatus(u16),
}
