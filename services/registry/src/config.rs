use ornix_config::types::AppConfig;

/// Registry service configuration.
#[derive(Debug, Clone)]
pub struct RegistryConfig {
    /// The address to bind the HTTP server to.
    pub bind_addr: String,
    /// The port to listen on.
    pub port: u16,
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
    /// S3 bucket for artifact storage.
    pub s3_bucket: String,
    /// Optional S3 endpoint URL (for MinIO).
    pub s3_endpoint_url: Option<String>,
    /// S3 region.
    pub s3_region: String,
}

impl RegistryConfig {
    /// Create the registry config from the shared `AppConfig`.
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            bind_addr: config.server.bind_addr.clone(),
            port: config.server.port,
            database_url: config.database.url.clone(),
            _database_max_connections: config.database.max_connections,
            database_auto_migrate: config.database.auto_migrate,
            tracing_enabled: config.observability.tracing_enabled,
            log_level: config.observability.log_level.clone(),
            service_name: "ornix-registry".to_string(),
            s3_bucket: config.shared_storage.s3_bucket.clone(),
            s3_endpoint_url: config.shared_storage.s3_endpoint_url.clone(),
            s3_region: config.shared_storage.s3_region.clone(),
        }
    }

    /// The full bind address string.
    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.bind_addr, self.port)
    }
}
