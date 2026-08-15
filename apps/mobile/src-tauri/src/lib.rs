mod commands;

use commands::{platform, sync};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(sync::AppState::new())
        .invoke_handler(tauri::generate_handler![
            // Platform commands
            platform::open_url,
            platform::copy_to_clipboard,
            platform::get_network_status,
            platform::scan_barcode,
            platform::get_device_info,
            platform::secure_store_get,
            platform::secure_store_set,
            platform::secure_store_delete,
            platform::biometric_auth,
            platform::vibrate,
            // Sync commands
            sync::get_sync_status,
            sync::trigger_sync,
            sync::get_offline_queue,
        ])
        .setup(|app| {
            let app_handle = app.handle().clone();

            // Set up sync manager background task for mobile
            tauri::async_runtime::spawn(async move {
                let sync_manager = ornix_sync::SyncManager::new(app_handle.clone());
                if let Err(e) = sync_manager.initialize().await {
                    tracing::error!("Failed to initialize sync manager: {}", e);
                }
            });

            tracing::info!("Ornix Mobile initialized successfully");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
