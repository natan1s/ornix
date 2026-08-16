mod config;
mod deploy;
mod download;
mod health;
mod reconcile;
mod register;
mod state;
mod verify;

use config::AgentConfig;
use ornix_config::loader::load_config;
use ornix_observability::tracing_setup::{init_tracing, TracingConfig};
use state::{AgentState, AgentStateEnum};

/// Entry point for the Ornix Agent service.
///
/// The agent runs on each node in the Ornix cluster and is responsible for:
/// - Registering with the control plane
/// - Running the reconciliation loop to stay in sync with desired state
/// - Downloading and verifying artifacts from the registry
/// - Deploying new versions using the state machine
/// - Reporting health status to the control plane
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Load Configuration ──────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let app_config = load_config(config_path.as_deref()).unwrap_or_default();

    let service_config = AgentConfig::from_app_config(&app_config);

    // ── 2. Initialize Tracing ──────────────────────────────────────────
    let tracing_config = TracingConfig {
        enabled: service_config.tracing_enabled,
        log_level: service_config.log_level.clone(),
        json_format: std::env::var("ORNIX_LOG_JSON").is_ok(),
        otlp_enabled: false,
        otlp_endpoint: None,
        service_name: service_config.service_name.clone(),
    };
    init_tracing(&tracing_config)?;

    tracing::info!(
        service = "ornix-agent",
        version = env!("CARGO_PKG_VERSION"),
        hostname = %service_config.hostname,
        "starting Ornix Agent"
    );

    // ── 3. Initialize Agent State ──────────────────────────────────────
    let mut agent_state = AgentState::new(service_config.agent_version.clone());

    // ── 4. Register with Control Plane ─────────────────────────────────
    tracing::info!(
        control_plane = %service_config.control_plane_url,
        "registering with control plane"
    );

    match register::register(&service_config).await {
        Ok(response) => {
            tracing::info!(
                node_id = %response.node_id,
                tenant_id = %response.tenant_id,
                desired_version = %response.desired_version,
                "node registered successfully"
            );
            agent_state.node_id = Some(response.node_id);
            agent_state.tenant_id = Some(response.tenant_id);
            agent_state.api_key = Some(response.api_key);
            agent_state.desired_version = response.desired_version;
            agent_state.transition(AgentStateEnum::Healthy);
        },
        Err(e) => {
            tracing::error!(error = %e, "failed to register with control plane");
            tracing::info!("agent will continue in degraded mode and retry registration");
            agent_state.transition(AgentStateEnum::Degraded);
        },
    }

    // ── 5. Start Main Loop ─────────────────────────────────────────────
    let mut heartbeat_interval = tokio::time::interval(std::time::Duration::from_secs(
        service_config.heartbeat_interval_secs,
    ));
    let mut reconcile_interval = tokio::time::interval(std::time::Duration::from_secs(
        service_config.reconcile_interval_secs,
    ));

    tracing::info!(
        heartbeat_secs = service_config.heartbeat_interval_secs,
        reconcile_secs = service_config.reconcile_interval_secs,
        "agent main loop started"
    );

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("received shutdown signal");
                break;
            }

            _ = heartbeat_interval.tick() => {
                if agent_state.is_registered() {
                    tracing::debug!("sending heartbeat");
                    if let Err(e) = health::send_health_report(&service_config, &agent_state).await {
                        tracing::warn!(error = %e, "heartbeat failed");
                    }
                } else {
                    // Try to register again.
                    tracing::info!("retrying registration");
                    match register::register(&service_config).await {
                        Ok(response) => {
                            tracing::info!(node_id = %response.node_id, "registration successful");
                            agent_state.node_id = Some(response.node_id);
                            agent_state.tenant_id = Some(response.tenant_id);
                            agent_state.api_key = Some(response.api_key);
                            agent_state.desired_version = response.desired_version;
                            agent_state.transition(AgentStateEnum::Healthy);
                        }
                        Err(e) => {
                            tracing::warn!(error = %e, "registration retry failed");
                        }
                    }
                }
            }

            _ = reconcile_interval.tick() => {
                if agent_state.is_healthy() {
                    tracing::debug!("running reconciliation");
                    match reconcile::reconcile(&service_config, &agent_state).await {
                        Ok(actions) => {
                            for action in actions {
                                tracing::info!(action = ?action, "executing reconcile action");
                                // TODO: Execute each reconcile action.
                            }
                        }
                        Err(e) => {
                            tracing::error!(error = %e, "reconciliation failed");
                        }
                    }
                }
            }
        }
    }

    tracing::info!("Ornix Agent shut down gracefully");
    Ok(())
}
