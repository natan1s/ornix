pub mod email;
pub mod outbox;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A job that can be executed by the worker.
#[async_trait]
pub trait Job: Send + Sync {
    /// The unique name of this job type.
    fn name(&self) -> &str;

    /// Execute the job.
    #[allow(dead_code)]
    async fn execute(&self, payload: &[u8]) -> JobResult;
}

/// Result of a job execution.
#[derive(Debug)]
#[allow(dead_code)]
pub enum JobResult {
    /// The job completed successfully.
    Ok,
    /// The job failed and should be retried.
    Retry {
        /// The error message.
        error: String,
        /// The number of seconds to wait before retrying.
        delay_secs: u64,
    },
    /// The job failed permanently.
    Failed(String),
}

/// A job descriptor read from the outbox queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct JobDescriptor {
    /// The unique job ID.
    pub id: Uuid,
    /// The job type name.
    pub job_type: String,
    /// The serialized job payload.
    pub payload: Vec<u8>,
    /// The number of times this job has been attempted.
    pub attempt: u32,
    /// The maximum number of attempts before giving up.
    pub max_attempts: u32,
    /// The tenant ID for this job.
    pub tenant_id: Option<Uuid>,
}
