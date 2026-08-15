mod app;
mod config;
mod routes;
mod state;

use std::sync::Arc;

use app::build_app;
use config::ControlPlaneConfig;
use ornix_config::loader::load_config;
use ornix_observability::tracing_setup::{TracingConfig, init_tracing};
use state::AppState;

/// Entry point for the Ornix Control Plane service.
///
/// The control plane is responsible for:
/// - Tenant management (create, update, delete, suspend)
/// - Deployment orchestration (create, monitor, rollback)
/// - Node registration and health monitoring
/// - Release management and promotion
/// - Feature flag management
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Load Configuration ──────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let app_config = load_config(config_path.as_deref()).unwrap_or_default();

    let service_config = ControlPlaneConfig::from_app_config(&app_config);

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
        service = "ornix-control-plane",
        version = env!("CARGO_PKG_VERSION"),
        "starting Ornix Control Plane"
    );

    // ── 3. Create Database Pool ────────────────────────────────────────
    let db_pool = ornix_database::create_pool(&service_config.database_url).await?;

    if service_config.database_auto_migrate {
        tracing::info!("running database migrations");
        ornix_database::migrate::run_migrations(&db_pool).await?;
    }

    // ── 4. Build Application ───────────────────────────────────────────
    let state = AppState {
        db_pool,
        config: Arc::new(service_config.clone()),
    };

    let app = build_app(state);

    let listen_addr = service_config.listen_addr();
    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;

    tracing::info!(addr = %listen_addr, "Control Plane listening");

    // ── 5. Serve with Graceful Shutdown ────────────────────────────────
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Control Plane shut down gracefully");
    Ok(())
}

/// Wait for a shutdown signal.
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install CTRL+C handler");
    tracing::info!("received shutdown signal");
}
