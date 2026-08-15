mod app;
mod config;
mod error;
mod extractors;
mod middleware;
mod routes;

use std::sync::Arc;

use app::{AppState, build_app};
use config::ApiServiceConfig;
use ornix_config::loader::load_config;
use ornix_observability::tracing_setup::{TracingConfig, init_tracing};

/// Entry point for the Ornix API server.
///
/// Bootstrapping order:
/// 1. Load configuration from file and environment.
/// 2. Initialize the tracing subscriber.
/// 3. Create the database connection pool.
/// 4. Build the Axum application with all routes and middleware.
/// 5. Bind to the configured address and start serving.
/// 6. Wait for graceful shutdown on CTRL+C.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Load Configuration ──────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let app_config = load_config(config_path.as_deref()).unwrap_or_default();

    let service_config = ApiServiceConfig::from_app_config(&app_config);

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
        service = "ornix-api",
        version = env!("CARGO_PKG_VERSION"),
        "starting Ornix API server"
    );

    // ── 3. Create Database Pool ────────────────────────────────────────
    tracing::info!(
        url = %service_config.database_url,
        max_connections = service_config.database_max_connections,
        "connecting to database"
    );

    let db_pool = ornix_database::create_pool(&service_config.database_url).await?;

    // Run migrations if configured.
    if service_config.database_auto_migrate {
        tracing::info!("running database migrations");
        ornix_database::migrate::run_migrations(&db_pool).await?;
    }

    // ── 4. Build Application State ─────────────────────────────────────
    let state = AppState {
        db_pool,
        config: Arc::new(service_config.clone()),
    };

    // ── 5. Build Axum App ──────────────────────────────────────────────
    let app = build_app(state);

    let listen_addr = service_config.listen_addr();
    let listener = tokio::net::TcpListener::bind(&listen_addr).await?;

    tracing::info!(
        addr = %listen_addr,
        "Ornix API server listening"
    );

    // ── 6. Serve with Graceful Shutdown ────────────────────────────────
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("Ornix API server shut down gracefully");
    Ok(())
}

/// Wait for a CTRL+C or SIGTERM signal to trigger graceful shutdown.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install CTRL+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("received CTRL+C, shutting down");
        },
        _ = terminate => {
            tracing::info!("received SIGTERM, shutting down");
        },
    }
}
