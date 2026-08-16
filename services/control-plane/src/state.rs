use std::sync::Arc;

use sqlx::PgPool;

use crate::config::ControlPlaneConfig;

/// Shared application state for the control plane service.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AppState {
    /// Database connection pool.
    pub db_pool: PgPool,
    /// The service configuration.
    pub config: Arc<ControlPlaneConfig>,
}
