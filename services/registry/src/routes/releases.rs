use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Release CRUD routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_releases).post(create_release))
        .route("/{release_id}", get(get_release).delete(delete_release))
        .route("/{release_id}/manifest", get(get_manifest))
}

/// A release summary.
#[derive(Debug, Serialize)]
pub struct ReleaseResponse {
    pub id: Uuid,
    pub version: String,
    pub channel: String,
    pub published_at: Option<String>,
    pub release_notes: Option<String>,
    pub is_latest: bool,
    pub mandatory: bool,
}

/// Request body for creating a release.
#[derive(Debug, Deserialize)]
pub struct CreateReleaseRequest {
    pub version: String,
    pub channel: String,
    #[allow(dead_code)]
    pub release_notes: Option<String>,
    #[allow(dead_code)]
    pub mandatory: Option<bool>,
}

/// A release manifest response.
#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ManifestResponse {
    pub release: ReleaseResponse,
    pub artifacts: Vec<ArtifactSummary>,
}

/// An artifact summary.
#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ArtifactSummary {
    pub id: Uuid,
    pub name: String,
    pub artifact_type: String,
    pub platform: String,
    pub checksum_sha256: String,
    pub size_bytes: u64,
}

/// List all releases.
async fn list_releases(State(_state): State<AppState>) -> impl IntoResponse {
    // TODO: Implement release listing from database.
    let releases: Vec<ReleaseResponse> = vec![];
    Json(releases)
}

/// Create a new release.
async fn create_release(
    State(_state): State<AppState>,
    Json(body): Json<CreateReleaseRequest>,
) -> impl IntoResponse {
    tracing::info!(
        version = %body.version,
        channel = %body.channel,
        "creating release"
    );
    // TODO: Implement release creation.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "created", "version": body.version })))
}

/// Get a release by ID.
async fn get_release(
    State(_state): State<AppState>,
    Path(release_id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(release_id = %release_id, "fetching release");
    // TODO: Implement release lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Delete a release.
async fn delete_release(
    State(_state): State<AppState>,
    Path(release_id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::info!(release_id = %release_id, "deleting release");
    // TODO: Implement release deletion.
    (StatusCode::NO_CONTENT, ())
}

/// Get the full manifest for a release.
async fn get_manifest(
    State(_state): State<AppState>,
    Path(release_id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(release_id = %release_id, "fetching release manifest");
    // TODO: Implement manifest lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
