use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

// ── Data Types ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct SyncStatus {
    pub state: String,
    pub last_synced_at: Option<String>,
    pub pending_count: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OfflineQueueItem {
    pub id: String,
    pub operation: String,
    pub entity_type: String,
    pub entity_id: String,
    pub created_at: String,
    pub retry_count: usize,
}

// ── App State ───────────────────────────────────────────────────────

pub struct AppState {
    sync_status: Arc<Mutex<SyncStatus>>,
    offline_queue: Arc<Mutex<Vec<OfflineQueueItem>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            sync_status: Arc::new(Mutex::new(SyncStatus {
                state: "idle".to_string(),
                last_synced_at: None,
                pending_count: 0,
                error: None,
            })),
            offline_queue: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

// ── Sync Commands ───────────────────────────────────────────────────

/// Get the current sync status.
#[tauri::command]
pub async fn get_sync_status(app: AppHandle) -> Result<SyncStatus, String> {
    let state = app.state::<AppState>();
    let status = state.sync_status.lock().await;
    Ok(status.clone())
}

/// Trigger a manual sync operation.
#[tauri::command]
pub async fn trigger_sync(app: AppHandle) -> Result<SyncStatus, String> {
    let state = app.state::<AppState>();

    // Update state to syncing
    {
        let mut status = state.sync_status.lock().await;
        status.state = "syncing".to_string();
        status.error = None;
    }

    // Perform the mobile-optimized sync
    let sync_result = perform_mobile_sync(&app).await;

    // Update state with result
    {
        let mut status = state.sync_status.lock().await;
        match sync_result {
            Ok(()) => {
                status.state = "idle".to_string();
                status.last_synced_at = Some(chrono::Utc::now().to_rfc3339());
                status.pending_count = 0;

                // Clear the offline queue on successful sync
                let mut queue = state.offline_queue.lock().await;
                queue.clear();
            },
            Err(e) => {
                status.state = "error".to_string();
                status.error = Some(e);
            },
        }

        Ok(status.clone())
    }
}

/// Get the current offline queue items.
#[tauri::command]
pub async fn get_offline_queue(app: AppHandle) -> Result<Vec<OfflineQueueItem>, String> {
    let state = app.state::<AppState>();
    let queue = state.offline_queue.lock().await;
    Ok(queue.clone())
}

// ── Internal Sync Logic ─────────────────────────────────────────────

async fn perform_mobile_sync(app: &AppHandle) -> Result<(), String> {
    tracing::info!("Starting mobile-optimized sync operation");

    // Use ornix-sync with mobile-specific options
    let sync_manager = ornix_sync::SyncManager::new(app.clone());

    // Sync with mobile-optimized batch size
    sync_manager
        .sync_with_options(ornix_sync::SyncOptions {
            batch_size: 50,
            compress: true,
            wifi_only: false,
        })
        .await?;

    tracing::info!("Mobile sync operation completed successfully");
    Ok(())
}
