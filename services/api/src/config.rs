use ornix_config::types::AppConfig;

/// API service-specific configuration.
///
/// Wraps the shared `AppConfig` and provides API-specific settings
/// derived from the global configuration.
#[derive(Debug, Clone)]
pub struct ApiServiceConfig {
    /// The address to bind the HTTP server to.
    pub bind_addr: String,
    /// The port to listen on.
    pub port: u16,
    /// Whether CORS is enabled.
    pub cors_enabled: bool,
    /// Allowed CORS origins.
    pub cors_origins: Vec<String>,
    /// The JWT secret for token validation.
    #[allow(dead_code)]
    pub jwt_secret: String,
    /// The JWT issuer.
    #[allow(dead_code)]
    pub jwt_issuer: String,
    /// The JWT audience.
    #[allow(dead_code)]
    pub jwt_audience: String,
    /// Database connection URL.
    pub database_url: String,
    /// Maximum database connections.
    pub database_max_connections: u32,
    /// Whether to run database migrations on startup.
    pub database_auto_migrate: bool,
    /// Whether tracing is enabled.
    pub tracing_enabled: bool,
    /// The log level.
    pub log_level: String,
    /// The service name for observability.
    pub service_name: String,
    /// Maximum request body size in bytes.
    #[allow(dead_code)]
    pub max_body_size: u64,
}

impl ApiServiceConfig {
    /// Create the API service config from the shared `AppConfig`.
    pub fn from_app_config(config: &AppConfig) -> Self {
        Self {
            bind_addr: config.server.bind_addr.clone(),
            port: config.server.port,
            cors_enabled: config.server.cors_enabled,
            cors_origins: config.server.cors_origins.clone(),
            jwt_secret: config.auth.jwt_secret.clone(),
            jwt_issuer: "ornix".to_string(),
            jwt_audience: "ornix-api".to_string(),
            database_url: config.database.url.clone(),
            database_max_connections: config.database.max_connections,
            database_auto_migrate: config.database.auto_migrate,
            tracing_enabled: config.observability.tracing_enabled,
            log_level: config.observability.log_level.clone(),
            service_name: config.observability.service_name.clone(),
            max_body_size: config.server.max_body_size,
        }
    }

    /// The full bind address string (e.g. "0.0.0.0:8080").
    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.bind_addr, self.port)
    }
}
