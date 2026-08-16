use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Release management routes.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_releases)).route("/{version}", get(get_release))
}

/// A release summary.
#[derive(Debug, Serialize)]
pub struct ReleaseSummary {
    pub id: Uuid,
    pub version: String,
    pub channel: String,
    pub published_at: Option<String>,
    pub is_latest: bool,
}

/// Query parameters for listing releases.
#[derive(Debug, Deserialize)]
pub struct ListReleasesQuery {
    /// Optional filter by channel.
    #[allow(dead_code)]
    pub channel: Option<String>,
    /// Optional filter for latest only.
    #[allow(dead_code)]
    pub latest_only: Option<bool>,
}

/// List releases.
async fn list_releases(
    State(_state): State<AppState>,
    Query(_query): Query<ListReleasesQuery>,
) -> impl IntoResponse {
    // TODO: Implement release listing.
    let releases: Vec<ReleaseSummary> = vec![];
    Json(releases)
}

/// Get a release by version.
async fn get_release(
    State(_state): State<AppState>,
    axum::extract::Path(version): axum::extract::Path<String>,
) -> impl IntoResponse {
    tracing::debug!(version = %version, "fetching release");
    // TODO: Implement release lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
