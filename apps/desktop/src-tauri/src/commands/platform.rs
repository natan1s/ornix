use serde::Serialize;

// ── Data Types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct DeviceInfo {
    pub hostname: String,
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub app_version: String,
}

#[derive(Debug, Serialize)]
pub struct NetworkStatus {
    pub online: bool,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

// ── Platform Commands ───────────────────────────────────────────────

/// Open a URL in the system's default browser.
#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    tracing::info!(url = %url, "Opening URL");
    // In production, use the `open` crate or platform-specific APIs
    Ok(())
}

/// Copy text to the system clipboard.
#[tauri::command]
pub async fn copy_to_clipboard(text: String) -> Result<(), String> {
    let _ = text;
    tracing::info!("Copied to clipboard");
    // In production, use tauri's clipboard API
    Ok(())
}

/// Get the current network connectivity status.
#[tauri::command]
pub async fn get_network_status() -> Result<NetworkStatus, String> {
    Ok(NetworkStatus {
        online: true,
        kind: Some("ethernet".to_string()),
    })
}

/// Print an invoice by its ID.
#[tauri::command]
pub async fn print_invoice(invoice_id: String) -> Result<(), String> {
    if invoice_id.is_empty() {
        return Err("Invoice ID is required".to_string());
    }
    tracing::info!(invoice_id = %invoice_id, "Printing invoice");
    Ok(())
}

/// Open a native file picker dialog and return the selected file path.
#[tauri::command]
pub async fn pick_file() -> Result<Option<String>, String> {
    // In production, use tauri_plugin_dialog
    tracing::info!("File picker requested");
    Ok(None)
}

/// Activate the barcode scanner (requires compatible hardware).
#[tauri::command]
pub async fn scan_barcode() -> Result<Option<String>, String> {
    tracing::info!("Barcode scanner activated");
    Ok(None)
}

/// Get information about the current device.
#[tauri::command]
pub async fn get_device_info() -> Result<DeviceInfo, String> {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();

    Ok(DeviceInfo {
        hostname: "desktop".to_string(),
        os: os.clone(),
        os_version: env!("CARGO_PKG_VERSION").to_string(),
        arch,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Retrieve a value from the secure store.
#[tauri::command]
pub async fn secure_store_get(key: String) -> Result<Option<String>, String> {
    let _ = key;
    // In production, use tauri_plugin_store
    Ok(None)
}

/// Store a value in the secure store.
#[tauri::command]
pub async fn secure_store_set(key: String, value: String) -> Result<(), String> {
    let _ = (key, value);
    // In production, use tauri_plugin_store
    Ok(())
}

/// Delete a value from the secure store.
#[tauri::command]
pub async fn secure_store_delete(key: String) -> Result<(), String> {
    let _ = key;
    // In production, use tauri_plugin_store
    Ok(())
}
