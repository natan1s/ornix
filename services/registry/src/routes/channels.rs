use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

/// Release channel routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_channels).post(create_channel))
        .route("/{channel_name}", get(get_channel))
        .route("/{channel_name}/latest", get(get_latest_release))
}

/// A release channel.
#[derive(Debug, Serialize)]
pub struct ChannelResponse {
    pub name: String,
    pub description: String,
    pub auto_update: bool,
    pub latest_version: Option<String>,
}

/// Request body for creating a channel.
#[derive(Debug, Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    #[allow(dead_code)]
    pub description: String,
    #[allow(dead_code)]
    pub auto_update: Option<bool>,
}

/// List all release channels.
async fn list_channels(State(_state): State<AppState>) -> impl IntoResponse {
    // TODO: Implement channel listing.
    let channels: Vec<ChannelResponse> = vec![];
    Json(channels)
}

/// Create a new release channel.
async fn create_channel(
    State(_state): State<AppState>,
    Json(body): Json<CreateChannelRequest>,
) -> impl IntoResponse {
    tracing::info!(name = %body.name, "creating release channel");
    // TODO: Implement channel creation.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "created" })))
}

/// Get a channel by name.
async fn get_channel(
    State(_state): State<AppState>,
    Path(channel_name): Path<String>,
) -> impl IntoResponse {
    tracing::debug!(channel = %channel_name, "fetching channel");
    // TODO: Implement channel lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Get the latest release for a channel.
async fn get_latest_release(
    State(_state): State<AppState>,
    Path(channel_name): Path<String>,
) -> impl IntoResponse {
    tracing::debug!(channel = %channel_name, "fetching latest release for channel");
    // TODO: Implement latest release lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
