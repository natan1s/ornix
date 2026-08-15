mod config;
mod jobs;
mod runner;

use config::WorkerConfig;
use jobs::email::EmailJob;
use jobs::outbox::OutboxPublisherJob;
use jobs::outbox::poll_outbox;
use ornix_config::loader::load_config;
use ornix_observability::tracing_setup::{TracingConfig, init_tracing};
use runner::JobRunner;

/// Entry point for the Ornix Worker service.
///
/// The worker is a background job processor that:
/// - Connects to NATS for event-driven processing
/// - Polls the outbox table for pending events
/// - Executes registered job handlers with bounded concurrency
/// - Supports retry logic for failed jobs
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Load Configuration ──────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let app_config = load_config(config_path.as_deref()).unwrap_or_default();

    let service_config = WorkerConfig::from_app_config(&app_config);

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
        service = "ornix-worker",
        version = env!("CARGO_PKG_VERSION"),
        "starting Ornix Worker"
    );

    // ── 3. Create Database Pool ────────────────────────────────────────
    let db_pool = ornix_database::create_pool(&service_config.database_url).await?;

    if service_config.database_auto_migrate {
        tracing::info!("running database migrations");
        ornix_database::migrate::run_migrations(&db_pool).await?;
    }

    // ── 4. Register Job Handlers ───────────────────────────────────────
    let mut runner = JobRunner::new(service_config.clone());
    runner.register(OutboxPublisherJob::new(service_config.clone()));
    runner.register(EmailJob);

    tracing::info!(
        handlers = runner.handler_count(),
        "job handlers registered"
    );

    // ── 5. Start Job Loop ──────────────────────────────────────────────
    tracing::info!(
        nats_url = %service_config.nats_url,
        max_concurrency = service_config.max_concurrency,
        "connecting to NATS"
    );

    // Connect to NATS.
    let _nats_client = async_nats::connect(&service_config.nats_url)
        .await
        .map_err(|e| anyhow::anyhow!("NATS connection failed: {}", e))?;

    tracing::info!("connected to NATS");

    // Start the outbox poller in the background.
    let outbox_config = service_config.clone();
    let outbox_handle = tokio::spawn(async move {
        if let Err(e) = poll_outbox(&outbox_config).await {
            tracing::error!(error = %e, "outbox poller failed");
        }
    });

    // ── 6. Wait for Shutdown ───────────────────────────────────────────
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install CTRL+C handler");

    tracing::info!("received shutdown signal, stopping worker");
    outbox_handle.abort();

    tracing::info!("Ornix Worker shut down gracefully");
    Ok(())
}
