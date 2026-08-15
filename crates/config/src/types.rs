use serde::{Deserialize, Serialize};

/// The root application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Database configuration.
    pub database: DatabaseConfig,
    /// Redis configuration.
    pub redis: RedisConfig,
    /// NATS configuration.
    pub nats: NatsConfig,
    /// Server configuration.
    pub server: ServerConfig,
    /// Authentication configuration.
    pub auth: AuthConfig,
    /// Shared storage configuration.
    pub shared_storage: SharedStorageConfig,
    /// Observability configuration.
    pub observability: ObservabilityConfig,
}

impl AppConfig {
    /// Load the application configuration from the default path.
    ///
    /// Uses the `ORNIX_CONFIG` environment variable if set, otherwise
    /// falls back to the built-in defaults.
    pub fn load() -> Result<Self, crate::loader::ConfigError> {
        let config_path = std::env::var("ORNIX_CONFIG").ok();
        crate::loader::load_config(config_path.as_deref())
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database: DatabaseConfig::default(),
            redis: RedisConfig::default(),
            nats: NatsConfig::default(),
            server: ServerConfig::default(),
            auth: AuthConfig::default(),
            shared_storage: SharedStorageConfig::default(),
            observability: ObservabilityConfig::default(),
        }
    }
}

/// Database (PostgreSQL) configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// The database connection URL.
    pub url: String,
    /// Maximum number of connections in the pool.
    pub max_connections: u32,
    /// Minimum number of idle connections in the pool.
    pub min_connections: u32,
    /// Whether to run migrations on startup.
    pub auto_migrate: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgres://localhost:5432/ornix".to_string(),
            max_connections: 20,
            min_connections: 5,
            auto_migrate: false,
        }
    }
}

/// Redis configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    /// The Redis connection URL.
    pub url: String,
    /// Optional password.
    pub password: Option<String>,
    /// Database number.
    pub db: u8,
    /// Connection pool size.
    pub pool_size: u32,
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            password: None,
            db: 0,
            pool_size: 10,
        }
    }
}

/// NATS configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatsConfig {
    /// The NATS server URL.
    pub url: String,
    /// Optional subject prefix.
    pub subject_prefix: Option<String>,
    /// Maximum reconnect attempts.
    pub max_reconnects: u32,
    /// Reconnect delay in milliseconds.
    pub reconnect_delay_ms: u64,
}

impl Default for NatsConfig {
    fn default() -> Self {
        Self {
            url: "nats://localhost:4222".to_string(),
            subject_prefix: Some("ornix".to_string()),
            max_reconnects: 10,
            reconnect_delay_ms: 1000,
        }
    }
}

/// Server (HTTP) configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// The address to bind to.
    pub bind_addr: String,
    /// The port to listen on.
    pub port: u16,
    /// The maximum request body size in bytes.
    pub max_body_size: u64,
    /// Whether to enable CORS.
    pub cors_enabled: bool,
    /// Allowed CORS origins.
    pub cors_origins: Vec<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "0.0.0.0".to_string(),
            port: 8080,
            max_body_size: 10 * 1024 * 1024, // 10 MB
            cors_enabled: true,
            cors_origins: vec!["http://localhost:3000".to_string()],
        }
    }
}

/// Authentication configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    /// The JWT signing secret.
    pub jwt_secret: String,
    /// JWT access token lifetime in seconds.
    pub access_token_lifetime_secs: u64,
    /// JWT refresh token lifetime in seconds.
    pub refresh_token_lifetime_secs: u64,
    /// The OIDC issuer URL (if using external IdP).
    pub oidc_issuer: Option<String>,
    /// The OIDC client ID.
    pub oidc_client_id: Option<String>,
    /// The OIDC client secret.
    pub oidc_client_secret: Option<String>,
    /// Whether MFA is required for all users.
    pub mfa_required: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "change-me-in-production".to_string(),
            access_token_lifetime_secs: 900,     // 15 minutes
            refresh_token_lifetime_secs: 604800,  // 7 days
            oidc_issuer: None,
            oidc_client_id: None,
            oidc_client_secret: None,
            mfa_required: false,
        }
    }
}

/// Shared storage configuration for file sharing between devices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedStorageConfig {
    /// Maximum file size allowed for upload (in bytes).
    pub max_file_size: u64,
    /// The local directory for caching shared files.
    pub cache_dir: String,
    /// How long cached files are kept before cleanup (in hours).
    pub cache_grace_period_hours: u32,
    /// How often the cleanup job runs (in minutes).
    pub cleanup_interval_minutes: u32,
    /// Maximum total cache size (in GB).
    pub max_cache_size_gb: u32,
    /// The S3 bucket for shared files.
    pub s3_bucket: String,
    /// Optional S3 endpoint URL (for MinIO, etc.).
    pub s3_endpoint_url: Option<String>,
    /// S3 region.
    pub s3_region: String,
}

impl Default for SharedStorageConfig {
    fn default() -> Self {
        Self {
            max_file_size: 50 * 1024 * 1024, // 50 MB
            cache_dir: "/tmp/ornix-cache".to_string(),
            cache_grace_period_hours: 24,
            cleanup_interval_minutes: 30,
            max_cache_size_gb: 10,
            s3_bucket: "ornix-shared".to_string(),
            s3_endpoint_url: None,
            s3_region: "us-east-1".to_string(),
        }
    }
}

/// Observability configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    /// Whether tracing is enabled.
    pub tracing_enabled: bool,
    /// The log level (e.g., "info", "debug", "trace").
    pub log_level: String,
    /// Whether to export traces via OTLP.
    pub otlp_enabled: bool,
    /// The OTLP endpoint URL.
    pub otlp_endpoint: Option<String>,
    /// The service name for tracing.
    pub service_name: String,
}

impl Default for ObservabilityConfig {
    fn default() -> Self {
        Self {
            tracing_enabled: true,
            log_level: "info".to_string(),
            otlp_enabled: false,
            otlp_endpoint: None,
            service_name: "ornix".to_string(),
        }
    }
}
