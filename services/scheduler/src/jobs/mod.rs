pub mod cleanup;

use async_trait::async_trait;

/// A scheduled job that runs at a fixed interval.
#[async_trait]
pub trait ScheduledJob: Send + Sync {
    /// The unique name of this job.
    fn name(&self) -> &str;

    /// How often this job should run, in seconds.
    fn interval_secs(&self) -> u64;

    /// Execute the job.
    async fn execute(&self) -> ScheduledJobResult;

    /// Whether this job should run immediately on startup.
    fn run_on_startup(&self) -> bool {
        false
    }
}

/// Result of a scheduled job execution.
#[derive(Debug)]
#[allow(dead_code)]
pub enum ScheduledJobResult {
    /// The job completed successfully.
    Ok,
    /// The job completed with a warning.
    Warning(String),
    /// The job failed.
    Failed(String),
}
