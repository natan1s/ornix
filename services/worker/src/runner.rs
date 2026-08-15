use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::config::WorkerConfig;
use crate::jobs::{Job, JobDescriptor, JobResult};

/// The job runner that executes jobs from the outbox queue.
///
/// The runner maintains a registry of job handlers and executes them
/// with bounded concurrency. If a job fails, it is retried up to
/// the configured maximum number of attempts.
pub struct JobRunner {
    /// The worker configuration.
    config: WorkerConfig,
    /// Registry of job handlers by job type name.
    handlers: HashMap<String, Arc<dyn Job>>,
    /// Semaphore to limit concurrent job execution.
    semaphore: Semaphore,
}

impl JobRunner {
    /// Create a new job runner with the given configuration.
    pub fn new(config: WorkerConfig) -> Self {
        let max_concurrency = config.max_concurrency;
        Self {
            config,
            handlers: HashMap::new(),
            semaphore: Semaphore::new(max_concurrency),
        }
    }

    /// Register a job handler.
    pub fn register(&mut self, job: impl Job + 'static) {
        let name = job.name().to_string();
        tracing::info!(job = %name, "registered job handler");
        self.handlers.insert(name, Arc::new(job));
    }

    /// Execute a job descriptor.
    ///
    /// This acquires a semaphore permit, dispatches the job to the
    /// appropriate handler, and handles retries.
    pub async fn execute(&self, descriptor: JobDescriptor) -> JobResult {
        let handler = match self.handlers.get(&descriptor.job_type) {
            Some(h) => h.clone(),
            None => {
                tracing::error!(
                    job_type = %descriptor.job_type,
                    job_id = %descriptor.id,
                    "no handler registered for job type"
                );
                return JobResult::Failed(format!(
                    "no handler for job type: {}",
                    descriptor.job_type
                ));
            }
        };

        // Acquire a permit to limit concurrency.
        let _permit = self
            .semaphore
            .acquire()
            .await
            .expect("semaphore not closed");

        tracing::info!(
            job_id = %descriptor.id,
            job_type = %descriptor.job_type,
            attempt = descriptor.attempt,
            "executing job"
        );

        let result = handler.execute(&descriptor.payload).await;

        match &result {
            JobResult::Ok => {
                tracing::info!(
                    job_id = %descriptor.id,
                    job_type = %descriptor.job_type,
                    "job completed successfully"
                );
            }
            JobResult::Retry { error, delay_secs } => {
                tracing::warn!(
                    job_id = %descriptor.id,
                    job_type = %descriptor.job_type,
                    attempt = descriptor.attempt,
                    max_attempts = descriptor.max_attempts,
                    error = %error,
                    delay_secs = %delay_secs,
                    "job failed, will retry"
                );
            }
            JobResult::Failed(error) => {
                tracing::error!(
                    job_id = %descriptor.id,
                    job_type = %descriptor.job_type,
                    error = %error,
                    "job failed permanently"
                );
            }
        }

        result
    }

    /// Get the number of registered job handlers.
    pub fn handler_count(&self) -> usize {
        self.handlers.len()
    }
}
