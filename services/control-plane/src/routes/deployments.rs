use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Deployment management routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_deployments).post(create_deployment))
        .route("/{deployment_id}", get(get_deployment))
}

/// A deployment summary.
#[derive(Debug, Serialize)]
pub struct DeploymentSummary {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub target_version: String,
    pub channel: String,
    pub status: String,
}

/// Request body for creating a deployment.
#[derive(Debug, Deserialize)]
pub struct CreateDeploymentRequest {
    /// The tenant to deploy to.
    pub tenant_id: Uuid,
    /// The target version.
    pub target_version: String,
    /// The release channel.
    pub channel: String,
}

/// List deployments.
async fn list_deployments(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    // TODO: Implement deployment listing.
    let deployments: Vec<DeploymentSummary> = vec![];
    Json(deployments)
}

/// Create a new deployment.
async fn create_deployment(
    State(_state): State<AppState>,
    Json(body): Json<CreateDeploymentRequest>,
) -> impl IntoResponse {
    tracing::info!(
        tenant_id = %body.tenant_id,
        version = %body.target_version,
        channel = %body.channel,
        "creating deployment"
    );
    // TODO: Implement deployment creation and event publishing.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "created" })))
}

/// Get a deployment by ID.
async fn get_deployment(
    State(_state): State<AppState>,
    axum::extract::Path(deployment_id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(deployment_id = %deployment_id, "fetching deployment");
    // TODO: Implement deployment lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
