use axum::extract::State;
use axum::response::IntoResponse;
use serde_json::json;

use crate::AppState;

/// Placeholder route for the v1 API.
///
/// Returns a list of available API modules. As modules are implemented,
/// they will be mounted under `/api/v1/` and listed here.
pub async fn api_v1_index(State(_state): State<AppState>) -> impl IntoResponse {
    let body = json!({
        "version": "v1",
        "modules": [
            "auth",
            "users",
            "tenants",
            "roles",
            "permissions",
            "inventory",
            "accounting",
            "sales",
            "purchasing",
            "crm",
            "hr",
            "files",
            "deployments",
        ],
        "message": "Ornix API v1 — modules will be available as they are implemented"
    });

    axum::Json(body)
}
