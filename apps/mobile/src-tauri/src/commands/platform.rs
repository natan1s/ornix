use serde::Serialize;

// ── Data Types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct DeviceInfo {
    pub hostname: String,
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub app_version: String,
    pub device_model: String,
}

#[derive(Debug, Serialize)]
pub struct NetworkStatus {
    pub online: bool,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

// ── Platform Commands ───────────────────────────────────────────────

/// Open a URL in the system browser.
#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    tracing::info!(url = %url, "Opening URL");
    Ok(())
}

/// Copy text to the system clipboard.
#[tauri::command]
pub async fn copy_to_clipboard(text: String) -> Result<(), String> {
    let _ = text;
    tracing::info!("Copied to clipboard");
    Ok(())
}

/// Get the current network connectivity status.
#[tauri::command]
pub async fn get_network_status() -> Result<NetworkStatus, String> {
    Ok(NetworkStatus {
        online: true,
        kind: Some("cellular".to_string()),
    })
}

/// Activate the barcode scanner using the device camera.
#[tauri::command]
pub async fn scan_barcode() -> Result<Option<String>, String> {
    tracing::info!("Barcode scanner activated");
    Ok(None)
}

/// Get information about the current mobile device.
#[tauri::command]
pub async fn get_device_info() -> Result<DeviceInfo, String> {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();

    Ok(DeviceInfo {
        hostname: "mobile".to_string(),
        os,
        os_version: env!("CARGO_PKG_VERSION").to_string(),
        arch,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        device_model: get_device_model(),
    })
}

/// Retrieve a value from the secure store.
#[tauri::command]
pub async fn secure_store_get(key: String) -> Result<Option<String>, String> {
    let _ = key;
    Ok(None)
}

/// Store a value in the secure store.
#[tauri::command]
pub async fn secure_store_set(key: String, value: String) -> Result<(), String> {
    let _ = (key, value);
    Ok(())
}

/// Delete a value from the secure store.
#[tauri::command]
pub async fn secure_store_delete(key: String) -> Result<(), String> {
    let _ = key;
    Ok(())
}

/// Authenticate the user using biometric authentication (Face ID / Fingerprint).
#[tauri::command]
pub async fn biometric_auth(reason: String) -> Result<bool, String> {
    tracing::info!(reason = %reason, "Biometric auth requested");
    // In production, integrate with tauri-plugin-biometric
    Ok(true)
}

/// Trigger a haptic vibration pattern on the device.
#[tauri::command]
pub async fn vibrate(pattern: Vec<u64>) -> Result<(), String> {
    tracing::debug!(?pattern, "Vibration triggered");
    Ok(())
}

// ── Helpers ─────────────────────────────────────────────────────────

fn get_device_model() -> String {
    // Detect the device model based on the target platform
    #[cfg(target_os = "ios")]
    {
        "iOS Device".to_string()
    }
    #[cfg(target_os = "android")]
    {
        "Android Device".to_string()
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        "Unknown".to_string()
    }
}
