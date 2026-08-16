use std::sync::Arc;

use sqlx::PgPool;

use crate::config::RegistryConfig;
use crate::storage::ArtifactStorage;

/// Shared application state for the registry service.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AppState {
    /// Database connection pool.
    pub db_pool: PgPool,
    /// The service configuration.
    pub config: Arc<RegistryConfig>,
    /// Artifact storage backend.
    pub storage: ArtifactStorage,
}
