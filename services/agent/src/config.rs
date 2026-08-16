use ornix_config::types::AppConfig;

/// Agent service configuration.
#[derive(Debug, Clone)]
pub struct AgentConfig {
    /// The control plane URL for registration and communication.
    pub control_plane_url: String,
    /// The registry URL for downloading artifacts.
    #[allow(dead_code)]
    pub registry_url: String,
    /// Whether tracing is enabled.
    pub tracing_enabled: bool,
    /// The log level.
    pub log_level: String,
    /// The service name for observability.
    pub service_name: String,
    /// The hostname of this node.
    pub hostname: String,
    /// The current agent version.
    pub agent_version: String,
    /// How often to send heartbeats (in seconds).
    pub heartbeat_interval_secs: u64,
    /// How often to run the reconciliation loop (in seconds).
    pub reconcile_interval_secs: u64,
    /// The local directory for storing downloaded artifacts.
    #[allow(dead_code)]
    pub artifact_dir: String,
    /// The local directory for storing agent state.
    #[allow(dead_code)]
    pub state_dir: String,
}

impl AgentConfig {
    /// Create the agent config from the shared `AppConfig`.
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            control_plane_url: "http://localhost:8081".to_string(),
            registry_url: "http://localhost:8082".to_string(),
            tracing_enabled: config.observability.tracing_enabled,
            log_level: config.observability.log_level.clone(),
            service_name: "ornix-agent".to_string(),
            hostname: std::env::var("HOSTNAME")
                .or_else(|_| std::env::var("ORNIX_HOSTNAME"))
                .unwrap_or_else(|_| "unknown".to_string()),
            agent_version: env!("CARGO_PKG_VERSION").to_string(),
            heartbeat_interval_secs: 30,
            reconcile_interval_secs: 60,
            artifact_dir: "/var/lib/ornix/artifacts".to_string(),
            state_dir: "/var/lib/ornix/agent".to_string(),
        }
    }
}
