use serde::{Deserialize, Serialize};
use std::time::Instant;
use uuid::Uuid;

/// The agent state machine.
///
/// The agent transitions through these states during its lifecycle:
///
/// ```text
/// Registered → Healthy → Updating → Healthy
///                 ↓           ↓
///             Degraded     Degraded
///                 ↓           ↓
///             Offline      Offline
///                              ↓
///                            Failed
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentStateEnum {
    /// The agent has registered with the control plane.
    Registered,
    /// The agent is healthy and running normally.
    Healthy,
    /// The agent is currently updating to a new version.
    Updating,
    /// The agent is in a degraded state (some features unavailable).
    Degraded,
    /// The agent is offline (not communicating with the control plane).
    Offline,
    /// The agent has failed and requires manual intervention.
    Failed,
}

impl std::fmt::Display for AgentStateEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentStateEnum::Registered => write!(f, "registered"),
            AgentStateEnum::Healthy => write!(f, "healthy"),
            AgentStateEnum::Updating => write!(f, "updating"),
            AgentStateEnum::Degraded => write!(f, "degraded"),
            AgentStateEnum::Offline => write!(f, "offline"),
            AgentStateEnum::Failed => write!(f, "failed"),
        }
    }
}

/// The runtime state of the agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentState {
    /// The current state of the agent.
    pub state: AgentStateEnum,
    /// The assigned node ID (set after registration).
    pub node_id: Option<Uuid>,
    /// The assigned tenant ID (set after registration).
    pub tenant_id: Option<Uuid>,
    /// The API key for authenticating with the control plane.
    pub api_key: Option<String>,
    /// The desired version (from the control plane).
    pub desired_version: String,
    /// The current running version.
    pub current_version: String,
    /// The list of enabled modules.
    pub enabled_modules: Vec<String>,
    /// The time when the agent was started.
    #[serde(skip)]
    pub started_at: Option<Instant>,
}

impl AgentState {
    /// Create a new agent state with default values.
    pub fn new(current_version: String) -> Self {
        Self {
            state: AgentStateEnum::Registered,
            node_id: None,
            tenant_id: None,
            api_key: None,
            desired_version: String::new(),
            current_version,
            enabled_modules: Vec::new(),
            started_at: Some(Instant::now()),
        }
    }

    /// Transition to a new state.
    pub fn transition(&mut self, new_state: AgentStateEnum) {
        tracing::info!(
            from = %self.state,
            to = %new_state,
            "agent state transition"
        );
        self.state = new_state;
    }

    /// Check if the agent is registered.
    pub fn is_registered(&self) -> bool {
        self.node_id.is_some()
    }

    /// Check if the agent is healthy.
    pub fn is_healthy(&self) -> bool {
        matches!(self.state, AgentStateEnum::Healthy | AgentStateEnum::Updating)
    }

    /// Get the uptime in seconds.
    pub fn uptime_secs(&self) -> u64 {
        self.started_at
            .map(|t| t.elapsed().as_secs())
            .unwrap_or(0)
    }
}
