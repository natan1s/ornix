use ornix_config::types::AppConfig;

/// Worker service configuration.
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// NATS server URL.
    pub nats_url: String,
    /// NATS subject prefix.
    pub nats_subject_prefix: Option<String>,
    /// Database connection URL.
    pub database_url: String,
    /// Maximum database connections.
    #[allow(dead_code)]
    pub database_max_connections: u32,
    /// Whether to run database migrations on startup.
    pub database_auto_migrate: bool,
    /// Whether tracing is enabled.
    pub tracing_enabled: bool,
    /// The log level.
    pub log_level: String,
    /// The service name for observability.
    pub service_name: String,
    /// Maximum number of concurrent jobs.
    pub max_concurrency: usize,
    /// Polling interval for the outbox table (in milliseconds).
    pub outbox_poll_interval_ms: u64,
}

impl WorkerConfig {
    /// Create the worker config from the shared `AppConfig`.
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            nats_url: config.nats.url.clone(),
            nats_subject_prefix: config.nats.subject_prefix.clone(),
            database_url: config.database.url.clone(),
            database_max_connections: config.database.max_connections,
            database_auto_migrate: config.database.auto_migrate,
            tracing_enabled: config.observability.tracing_enabled,
            log_level: config.observability.log_level.clone(),
            service_name: "ornix-worker".to_string(),
            max_concurrency: 10,
            outbox_poll_interval_ms: 100,
        }
    }
}
