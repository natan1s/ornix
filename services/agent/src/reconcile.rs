use serde::{Deserialize, Serialize};

use crate::config::AgentConfig;
use crate::state::AgentState;

/// The desired state of the node, as reported by the control plane.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct DesiredState {
    /// The target version to deploy.
    pub target_version: String,
    /// The release channel.
    pub channel: String,
    /// The list of enabled modules.
    pub enabled_modules: Vec<String>,
    /// The list of enabled feature flags.
    pub feature_flags: Vec<String>,
}

/// The actual state of the node.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct ActualState {
    /// The currently running version.
    pub current_version: String,
    /// The list of active modules.
    pub active_modules: Vec<String>,
    /// The list of active feature flags.
    pub active_feature_flags: Vec<String>,
}

/// A reconciliation action that needs to be taken.
#[derive(Debug)]
#[allow(dead_code)]
pub enum ReconcileAction {
    /// No action needed — the node is in sync.
    Noop,
    /// A new version needs to be deployed.
    DeployVersion { target: String, channel: String },
    /// A module needs to be enabled.
    EnableModule(String),
    /// A module needs to be disabled.
    DisableModule(String),
    /// A feature flag needs to be toggled.
    ToggleFeatureFlag { key: String, enabled: bool },
}

/// Run the reconciliation loop.
///
/// The reconciliation loop compares the desired state (from the control
/// plane) with the actual state (from the local agent) and produces
/// a list of actions to bring the node into the desired state.
pub async fn reconcile(
    config: &AgentConfig,
    state: &AgentState,
) -> Result<Vec<ReconcileAction>, ReconcileError> {
    tracing::debug!("starting reconciliation");

    // In a full implementation, this would:
    // 1. Fetch the desired state from the control plane.
    // 2. Compare with the actual state.
    // 3. Compute the diff and produce actions.
    //
    // For now, we return Noop.
    let mut actions = Vec::new();

    // TODO: Fetch desired state from control plane.
    // For now, just compare versions.
    let desired_version = state.desired_version.clone();
    let current_version = config.agent_version.clone();

    if desired_version != current_version && !desired_version.is_empty() {
        tracing::info!(
            current = %current_version,
            desired = %desired_version,
            "version mismatch detected"
        );
        actions.push(ReconcileAction::DeployVersion {
            target: desired_version,
            channel: "stable".to_string(),
        });
    }

    if actions.is_empty() {
        tracing::debug!("node is in sync, no actions needed");
    } else {
        tracing::info!(action_count = actions.len(), "reconciliation actions planned");
    }

    Ok(actions)
}

/// Errors that can occur during reconciliation.
#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum ReconcileError {
    /// Failed to fetch the desired state.
    #[error("failed to fetch desired state: {0}")]
    FetchFailed(String),

    /// Failed to compute the diff.
    #[error("diff computation failed: {0}")]
    DiffFailed(String),
}
