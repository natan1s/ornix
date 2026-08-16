use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AgentState;

/// Deployment state machine.
///
/// The deployment process follows a strict state machine to ensure
/// safe and reliable updates:
///
/// ```text
/// Idle → Downloading → Verifying → Staging → Swapping → Running
///                                            ↓
///                                        RollingBack
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum DeploymentState {
    /// No deployment in progress.
    Idle,
    /// Downloading the new artifact.
    Downloading,
    /// Verifying the artifact checksum and signature.
    Verifying,
    /// Staging the new version alongside the current one.
    Staging,
    /// Swapping the current version with the new one.
    Swapping,
    /// The new version is running.
    Running,
    /// Rolling back to the previous version.
    RollingBack,
    /// The deployment failed.
    Failed,
}

/// A deployment descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Deployment {
    /// Unique deployment ID.
    pub id: Uuid,
    /// The target version.
    pub target_version: String,
    /// The current state of the deployment.
    pub state: DeploymentState,
    /// When the deployment started.
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the deployment completed.
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// An error message if the deployment failed.
    pub error: Option<String>,
}

impl Deployment {
    /// Create a new deployment for the given target version.
    #[allow(dead_code)]
    pub fn new(target_version: String) -> Self {
        Self {
            id: Uuid::now_v7(),
            target_version,
            state: DeploymentState::Idle,
            started_at: None,
            completed_at: None,
            error: None,
        }
    }

    /// Advance the deployment to the next state.
    #[allow(dead_code)]
    pub fn advance(&mut self) -> Result<(), DeployError> {
        let next = match self.state {
            DeploymentState::Idle => DeploymentState::Downloading,
            DeploymentState::Downloading => DeploymentState::Verifying,
            DeploymentState::Verifying => DeploymentState::Staging,
            DeploymentState::Staging => DeploymentState::Swapping,
            DeploymentState::Swapping => DeploymentState::Running,
            DeploymentState::Running => return Ok(()), // terminal state
            DeploymentState::RollingBack => DeploymentState::Idle,
            DeploymentState::Failed => {
                return Err(DeployError::InvalidTransition(
                    "cannot advance from failed state".to_string(),
                ))
            },
        };

        tracing::info!(
            deployment_id = %self.id,
            from = ?self.state,
            to = ?next,
            "advancing deployment state"
        );

        self.state = next;
        Ok(())
    }

    /// Mark the deployment as failed.
    #[allow(dead_code)]
    pub fn fail(&mut self, error: String) {
        tracing::error!(
            deployment_id = %self.id,
            error = %error,
            "deployment failed"
        );
        self.state = DeploymentState::Failed;
        self.error = Some(error);
        self.completed_at = Some(chrono::Utc::now());
    }

    /// Start a rollback.
    #[allow(dead_code)]
    pub fn rollback(&mut self) {
        tracing::warn!(
            deployment_id = %self.id,
            "starting rollback"
        );
        self.state = DeploymentState::RollingBack;
    }
}

/// Errors that can occur during deployment.
#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum DeployError {
    /// An invalid state transition was attempted.
    #[error("invalid state transition: {0}")]
    InvalidTransition(String),

    /// The artifact download failed.
    #[error("download failed: {0}")]
    DownloadFailed(String),

    /// The artifact verification failed.
    #[error("verification failed: {0}")]
    VerificationFailed(String),

    /// The staging step failed.
    #[error("staging failed: {0}")]
    StagingFailed(String),

    /// The swap step failed.
    #[error("swap failed: {0}")]
    SwapFailed(String),
}

/// Execute a deployment by running through the state machine.
///
/// This is the main entry point for deploying a new version. It
/// drives the deployment through each state, handling errors
/// and triggering rollbacks if necessary.
#[allow(dead_code)]
pub async fn execute_deployment(
    deployment: &mut Deployment,
    _config: &crate::config::AgentConfig,
    _agent_state: &AgentState,
) -> Result<(), DeployError> {
    deployment.started_at = Some(chrono::Utc::now());

    // Step 1: Download
    deployment.advance()?; // Idle → Downloading
    tracing::info!(
        version = %deployment.target_version,
        "downloading artifact"
    );
    // TODO: Call crate::download::download_artifact()
    // If download fails, call deployment.fail() and return.

    // Step 2: Verify
    deployment.advance()?; // Downloading → Verifying
    tracing::info!("verifying artifact");
    // TODO: Call crate::verify::verify_artifact()
    // If verification fails, call deployment.fail() and return.

    // Step 3: Stage
    deployment.advance()?; // Verifying → Staging
    tracing::info!("staging new version");
    // TODO: Stage the new version alongside the current one.

    // Step 4: Swap
    deployment.advance()?; // Staging → Swapping
    tracing::info!("swapping to new version");
    // TODO: Atomically swap the current version with the new one.

    // Step 5: Running
    deployment.advance()?; // Swapping → Running
    deployment.completed_at = Some(chrono::Utc::now());
    tracing::info!(
        version = %deployment.target_version,
        "deployment completed successfully"
    );

    Ok(())
}
