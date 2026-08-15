use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, Router, routing::get};
use serde::Serialize;
use uuid::Uuid;

use crate::state::AppState;

/// Artifact upload/download routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_artifacts))
        .route("/upload", axum::routing::post(upload_artifact))
        .route("/{artifact_id}", get(get_artifact))
        .route("/{artifact_id}/download", get(download_artifact))
}

/// An artifact response.
#[derive(Debug, Serialize)]
pub struct ArtifactResponse {
    pub id: Uuid,
    pub release_id: Uuid,
    pub name: String,
    pub artifact_type: String,
    pub platform: String,
    pub checksum_sha256: String,
    pub signature_hex: String,
    pub size_bytes: u64,
    pub download_url: String,
}

/// List artifacts for a release.
async fn list_artifacts(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    // TODO: Implement artifact listing.
    let artifacts: Vec<ArtifactResponse> = vec![];
    Json(artifacts)
}

/// Upload a new artifact.
async fn upload_artifact(
    State(_state): State<AppState>,
    _multipart: Multipart,
) -> impl IntoResponse {
    tracing::info!("uploading artifact");
    // TODO: Implement artifact upload:
    // 1. Parse multipart form data.
    // 2. Verify checksum and signature.
    // 3. Upload to S3.
    // 4. Store metadata in database.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "uploaded" })))
}

/// Get artifact metadata.
async fn get_artifact(
    State(_state): State<AppState>,
    Path(artifact_id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(artifact_id = %artifact_id, "fetching artifact");
    // TODO: Implement artifact lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Download an artifact (redirect to presigned URL).
async fn download_artifact(
    State(_state): State<AppState>,
    Path(artifact_id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(artifact_id = %artifact_id, "downloading artifact");
    // TODO: Implement artifact download via presigned URL redirect.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
