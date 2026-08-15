use std::path::Path;

use async_trait::async_trait;

use super::{ScheduledJob, ScheduledJobResult};
use crate::config::SchedulerConfig;

/// Cache cleanup job.
///
/// This job periodically scans the shared file cache directory and
/// removes files that are older than the configured grace period.
/// It also enforces the maximum cache size by evicting the oldest
/// files first.
pub struct CleanupJob {
    /// The cache directory to clean.
    cache_dir: String,
    /// How long files are kept before cleanup (in hours).
    grace_period_hours: u32,
    /// Maximum total cache size in GB.
    max_cache_size_gb: u32,
}

impl CleanupJob {
    /// Create a new cleanup job from the scheduler config.
    pub fn new(config: &SchedulerConfig) -> Self {
        Self {
            cache_dir: config.cache_dir.clone(),
            grace_period_hours: config.cache_grace_period_hours,
            max_cache_size_gb: config.max_cache_size_gb,
        }
    }
}

#[async_trait]
impl ScheduledJob for CleanupJob {
    fn name(&self) -> &str {
        "scheduler.cache_cleanup"
    }

    fn interval_secs(&self) -> u64 {
        1800 // 30 minutes
    }

    fn run_on_startup(&self) -> bool {
        true
    }

    async fn execute(&self) -> ScheduledJobResult {
        tracing::info!(
            cache_dir = %self.cache_dir,
            grace_period_hours = self.grace_period_hours,
            max_cache_size_gb = self.max_cache_size_gb,
            "starting cache cleanup"
        );

        let cache_path = Path::new(&self.cache_dir);

        if !cache_path.exists() {
            tracing::info!(dir = %self.cache_dir, "cache directory does not exist, skipping");
            return ScheduledJobResult::Ok;
        }

        // TODO: Implement full cache cleanup:
        // 1. Walk the cache directory.
        // 2. For each file, check its modification time.
        // 3. If the file is older than the grace period, delete it.
        // 4. If the total cache size exceeds the maximum, evict the oldest files.
        // 5. Log statistics (files deleted, bytes freed, etc.).
        //
        // For now, just log a placeholder message.
        tracing::info!("cache cleanup completed (stub)");

        ScheduledJobResult::Ok
    }
}

/// Calculate the total size of a directory in bytes.
///
/// This is a helper function for the cleanup job. In a production
/// implementation, this would be more robust (handle symlinks,
/// permission errors, etc.).
#[allow(dead_code)]
fn calculate_dir_size(path: &Path) -> u64 {
    let mut total_size = 0u64;

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    total_size += metadata.len();
                } else if metadata.is_dir() {
                    total_size += calculate_dir_size(&entry.path());
                }
            }
        }
    }

    total_size
}
