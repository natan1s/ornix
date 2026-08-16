use crate::types::AppConfig;
use thiserror::Error;

/// Errors that can occur during config loading.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// The config file could not be found.
    #[error("config file not found: {0}")]
    FileNotFound(String),

    /// The config file could not be read.
    #[error("failed to read config file: {0}")]
    ReadError(String),

    /// The config file contains invalid syntax.
    #[error("invalid config syntax: {0}")]
    SyntaxError(String),

    /// A required config value is missing.
    #[error("missing config value: {0}")]
    MissingValue(String),

    /// A config value is invalid.
    #[error("invalid config value for {key}: {reason}")]
    InvalidValue { key: String, reason: String },

    /// A required environment variable is missing.
    #[error("missing environment variable: {0}")]
    MissingEnvVar(String),

    /// An environment variable has an invalid value.
    #[error("invalid environment variable {key}: {reason}")]
    InvalidEnvVar { key: String, reason: String },
}

/// The source of a configuration value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSource {
    /// The value comes from an environment variable.
    Env,
    /// The value comes from a config file.
    File,
    /// The value is a built-in default.
    Default,
}

impl std::fmt::Display for ConfigSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigSource::Env => write!(f, "env"),
            ConfigSource::File => write!(f, "file"),
            ConfigSource::Default => write!(f, "default"),
        }
    }
}

/// Load the application configuration.
///
/// Configuration is loaded in the following priority order (highest first):
/// 1. Environment variables (prefixed with `ORNIX_`)
/// 2. Config file (JSON or TOML)
/// 3. Built-in defaults
///
/// Environment variables are mapped to config keys by converting to
/// uppercase and replacing dots with underscores. For example,
/// `database.host` becomes `ORNIX_DATABASE_HOST`.
pub fn load_config(config_path: Option<&str>) -> Result<AppConfig, ConfigError> {
    let mut config = AppConfig::default();

    // Layer 1: Load from file if provided.
    if let Some(path) = config_path {
        let content = std::fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ConfigError::FileNotFound(path.to_string())
            } else {
                ConfigError::ReadError(e.to_string())
            }
        })?;

        let file_config: AppConfig =
            serde_json::from_str(&content).map_err(|e| ConfigError::SyntaxError(e.to_string()))?;

        // Merge file config over defaults.
        config = merge_config(config, file_config);
    }

    // Layer 2: Override with environment variables.
    config = apply_env_overrides(config)?;

    Ok(config)
}

/// Merge two configs, with `overlay` taking precedence over `base`.
fn merge_config(base: AppConfig, overlay: AppConfig) -> AppConfig {
    // Simple merge: overlay replaces base entirely.
    // In a more sophisticated implementation, we would merge field-by-field.
    let _ = base;
    overlay
}

/// Apply environment variable overrides to the config.
fn apply_env_overrides(mut config: AppConfig) -> Result<AppConfig, ConfigError> {
    // Database
    if let Ok(val) = std::env::var("DATABASE_URL") {
        config.database.url = val;
    }
    if let Ok(val) = std::env::var("ORNIX_DATABASE_MAX_CONNECTIONS") {
        config.database.max_connections = val.parse().unwrap_or(config.database.max_connections);
    }
    if let Ok(val) = std::env::var("ORNIX_DATABASE_AUTO_MIGRATE") {
        config.database.auto_migrate = val.parse().unwrap_or(config.database.auto_migrate);
    }

    // Redis
    if let Ok(val) = std::env::var("REDIS_URL") {
        config.redis.url = val;
    }

    // NATS
    if let Ok(val) = std::env::var("NATS_URL") {
        config.nats.url = val;
    }

    // Server
    if let Ok(val) = std::env::var("API_HOST") {
        config.server.bind_addr = val;
    }
    if let Ok(val) = std::env::var("API_PORT") {
        config.server.port = val.parse().unwrap_or(config.server.port);
    }

    // Auth
    if let Ok(val) = std::env::var("JWT_SECRET") {
        config.auth.jwt_secret = val;
    }
    if let Ok(val) = std::env::var("OIDC_ISSUER_URL") {
        config.auth.oidc_issuer = Some(val);
    }
    if let Ok(val) = std::env::var("OIDC_CLIENT_ID") {
        config.auth.oidc_client_id = Some(val);
    }
    if let Ok(val) = std::env::var("OIDC_CLIENT_SECRET") {
        config.auth.oidc_client_secret = Some(val);
    }

    // Shared storage
    if let Ok(val) = std::env::var("SHARED_STORAGE_MAX_FILE_SIZE") {
        config.shared_storage.max_file_size =
            val.parse().unwrap_or(config.shared_storage.max_file_size);
    }
    if let Ok(val) = std::env::var("SHARED_STORAGE_CACHE_DIR") {
        config.shared_storage.cache_dir = val;
    }
    if let Ok(val) = std::env::var("SHARED_STORAGE_CACHE_GRACE_PERIOD_HOURS") {
        config.shared_storage.cache_grace_period_hours =
            val.parse().unwrap_or(config.shared_storage.cache_grace_period_hours);
    }

    // MinIO / S3
    if let Ok(val) = std::env::var("MINIO_ENDPOINT") {
        config.shared_storage.s3_endpoint_url = Some(val);
    }
    if let Ok(val) = std::env::var("MINIO_BUCKET") {
        config.shared_storage.s3_bucket = val;
    }

    // Observability
    if let Ok(val) = std::env::var("ORNIX_OTEL_ENDPOINT") {
        config.observability.otlp_endpoint = Some(val);
    }

    Ok(config)
}
