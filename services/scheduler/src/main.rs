mod config;
mod jobs;

use config::SchedulerConfig;
use futures::FutureExt;
use jobs::cleanup::CleanupJob;
use jobs::{ScheduledJob, ScheduledJobResult};
use ornix_config::loader::load_config;
use ornix_observability::tracing_setup::{init_tracing, TracingConfig};

/// Entry point for the Ornix Scheduler service.
///
/// The scheduler runs periodic background jobs such as:
/// - Cache cleanup (removing expired shared files)
/// - Database maintenance (vacuuming, analyzing)
/// - Health monitoring and alerting
/// - Report generation
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Load Configuration ──────────────────────────────────────────
    let config_path = std::env::args().nth(1);
    let app_config = load_config(config_path.as_deref()).unwrap_or_default();

    let service_config = SchedulerConfig::from_app_config(&app_config);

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
        service = "ornix-scheduler",
        version = env!("CARGO_PKG_VERSION"),
        "starting Ornix Scheduler"
    );

    // ── 3. Create Database Pool ────────────────────────────────────────
    let db_pool = ornix_database::create_pool(&service_config.database_url).await?;

    if service_config.database_auto_migrate {
        tracing::info!("running database migrations");
        ornix_database::migrate::run_migrations(&db_pool).await?;
    }

    // ── 4. Register Scheduled Jobs ─────────────────────────────────────
    let cleanup_job = CleanupJob::new(&service_config);

    let jobs: Vec<Box<dyn ScheduledJob>> = vec![Box::new(cleanup_job)];

    tracing::info!(job_count = jobs.len(), "scheduled jobs registered");

    // ── 5. Start Scheduler Loop ────────────────────────────────────────
    let mut intervals: Vec<tokio::time::Interval> = jobs
        .iter()
        .map(|job| {
            let mut interval =
                tokio::time::interval(std::time::Duration::from_secs(job.interval_secs()));
            // Consume the first immediate tick for jobs that don't run on startup
            if !job.run_on_startup() {
                interval.tick().now_or_never();
            }
            interval
        })
        .collect();

    tracing::info!("scheduler loop started");

    // Run jobs on startup if configured.
    for (i, job) in jobs.iter().enumerate() {
        if job.run_on_startup() {
            tracing::info!(job = job.name(), "running startup job");
            match job.execute().await {
                ScheduledJobResult::Ok => {
                    tracing::info!(job = job.name(), "startup job completed");
                },
                ScheduledJobResult::Warning(msg) => {
                    tracing::warn!(job = job.name(), msg = %msg, "startup job completed with warning");
                },
                ScheduledJobResult::Failed(msg) => {
                    tracing::error!(job = job.name(), msg = %msg, "startup job failed");
                },
            }
            intervals[i].tick().await; // consume the first tick
        }
    }

    // ── 6. Main Scheduler Loop ─────────────────────────────────────────
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("received shutdown signal");
                break;
            }
            _ = intervals[0].tick() => {
                let job = &jobs[0];
                tracing::debug!(job = job.name(), "executing scheduled job");
                match job.execute().await {
                    ScheduledJobResult::Ok => {
                        tracing::info!(job = job.name(), "job completed");
                    }
                    ScheduledJobResult::Warning(msg) => {
                        tracing::warn!(job = job.name(), msg = %msg, "job completed with warning");
                    }
                    ScheduledJobResult::Failed(msg) => {
                        tracing::error!(job = job.name(), msg = %msg, "job failed");
                    }
                }
            }
        }
    }

    tracing::info!("Ornix Scheduler shut down gracefully");
    Ok(())
}
