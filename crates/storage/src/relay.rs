use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during file relay operations.
#[derive(Debug, Error)]
pub enum RelayError {
    /// The source device is not connected.
    #[error("source device not connected: {0}")]
    SourceNotConnected(Uuid),

    /// The recipient device is not connected.
    #[error("recipient device not connected: {0}")]
    RecipientNotConnected(Uuid),

    /// The relay timed out.
    #[error("relay timed out after {0}ms")]
    Timeout(u64),

    /// The file transfer failed.
    #[error("transfer failed: {0}")]
    TransferFailed(String),

    /// The relay was cancelled.
    #[error("relay cancelled")]
    Cancelled,
}

/// The status of a file relay operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelayStatus {
    /// The relay is waiting for the source device to upload.
    PendingUpload,
    /// The source device is uploading the file.
    Uploading,
    /// The file is being cached on the server.
    Caching,
    /// The file is ready for the recipient to download.
    ReadyForDownload,
    /// The recipient is downloading the file.
    Downloading,
    /// The relay has completed successfully.
    Completed,
    /// The relay failed.
    Failed,
    /// The relay was cancelled.
    Cancelled,
}

/// A stream for relaying file data between devices.
#[derive(Debug)]
pub struct RelayStream {
    /// The relay operation ID.
    pub relay_id: Uuid,
    /// The current status of the relay.
    pub status: RelayStatus,
    /// The total expected size of the file.
    pub total_size: Option<u64>,
    /// The number of bytes transferred so far.
    pub bytes_transferred: u64,
}

impl RelayStream {
    /// Create a new relay stream.
    pub fn new(relay_id: Uuid) -> Self {
        Self {
            relay_id,
            status: RelayStatus::PendingUpload,
            total_size: None,
            bytes_transferred: 0,
        }
    }

    /// Update the status of the relay.
    pub fn set_status(&mut self, status: RelayStatus) {
        self.status = status;
    }

    /// Record bytes transferred.
    pub fn record_transfer(&mut self, bytes: u64) {
        self.bytes_transferred += bytes;
    }

    /// Calculate the progress as a fraction (0.0 to 1.0).
    pub fn progress(&self) -> Option<f64> {
        self.total_size
            .map(|total| self.bytes_transferred as f64 / total as f64)
    }
}

/// The file relay coordinates file transfers between devices.
///
/// When a user shares a file from one device to another, the relay
/// temporarily caches the file so that the recipient can download it
/// even if the source device goes offline.
#[derive(Debug)]
pub struct FileRelay {
    /// Maximum time to wait for the source device to upload (in seconds).
    pub upload_timeout_secs: u64,
    /// Maximum time the file stays cached for the recipient (in seconds).
    pub download_window_secs: u64,
}

impl FileRelay {
    /// Create a new file relay.
    pub fn new(upload_timeout_secs: u64, download_window_secs: u64) -> Self {
        Self {
            upload_timeout_secs,
            download_window_secs,
        }
    }

    /// Initiate a file relay from a source device to a recipient.
    ///
    /// Returns a `RelayStream` that can be used to track the progress
    /// of the relay operation.
    pub async fn relay_file(
        &self,
        source_device: Uuid,
        recipient: Uuid,
    ) -> Result<RelayStream, RelayError> {
        let relay_id = Uuid::now_v7();
        let mut stream = RelayStream::new(relay_id);

        tracing::info!(
            relay_id = %relay_id,
            source_device = %source_device,
            recipient = %recipient,
            "initiating file relay"
        );

        // In a full implementation, this would:
        // 1. Notify the source device to start uploading
        // 2. Stream the data into the shared cache
        // 3. Notify the recipient that the file is ready
        // 4. Track the transfer progress

        stream.set_status(RelayStatus::PendingUpload);
        Ok(stream)
    }
}
