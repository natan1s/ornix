use ornix_config::types::AppConfig;

/// Scheduler service configuration.
#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    /// Database connection URL.
    pub database_url: String,
    /// Maximum database connections.
    pub _database_max_connections: u32,
    /// Whether to run database migrations on startup.
    pub database_auto_migrate: bool,
    /// Whether tracing is enabled.
    pub tracing_enabled: bool,
    /// The log level.
    pub log_level: String,
    /// The service name for observability.
    pub service_name: String,
    /// How often the cleanup job runs (in minutes).
    pub _cleanup_interval_minutes: u32,
    /// How long cached files are kept before cleanup (in hours).
    pub cache_grace_period_hours: u32,
    /// Maximum total cache size (in GB).
    pub max_cache_size_gb: u32,
    /// The cache directory for shared files.
    pub cache_dir: String,
}

impl SchedulerConfig {
    /// Create the scheduler config from the shared `AppConfig`.
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            database_url: config.database.url.clone(),
            _database_max_connections: config.database.max_connections,
            database_auto_migrate: config.database.auto_migrate,
            tracing_enabled: config.observability.tracing_enabled,
            log_level: config.observability.log_level.clone(),
            service_name: "ornix-scheduler".to_string(),
            _cleanup_interval_minutes: config.shared_storage.cleanup_interval_minutes,
            cache_grace_period_hours: config.shared_storage.cache_grace_period_hours,
            max_cache_size_gb: config.shared_storage.max_cache_size_gb,
            cache_dir: config.shared_storage.cache_dir.clone(),
        }
    }
}
