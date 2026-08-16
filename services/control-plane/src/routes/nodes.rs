use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Node management routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_nodes))
        .route("/{node_id}", get(get_node))
        .route("/{node_id}/status", get(get_node_status))
}

/// A node summary.
#[derive(Debug, Serialize)]
pub struct NodeSummary {
    pub id: Uuid,
    pub hostname: String,
    pub version: String,
    pub status: String,
    pub last_heartbeat: Option<String>,
}

/// Query parameters for listing nodes.
#[derive(Debug, Deserialize)]
pub struct ListNodesQuery {
    /// Optional filter by status.
    #[allow(dead_code)]
    pub status: Option<String>,
    /// Optional filter by tenant.
    #[allow(dead_code)]
    pub tenant_id: Option<Uuid>,
}

/// List all registered nodes.
async fn list_nodes(
    State(_state): State<AppState>,
    Query(_query): Query<ListNodesQuery>,
) -> impl IntoResponse {
    // TODO: Implement node listing.
    let nodes: Vec<NodeSummary> = vec![];
    Json(nodes)
}

/// Get a node by ID.
async fn get_node(
    State(_state): State<AppState>,
    axum::extract::Path(node_id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(node_id = %node_id, "fetching node");
    // TODO: Implement node lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Get the health status of a node.
async fn get_node_status(
    State(_state): State<AppState>,
    axum::extract::Path(node_id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(node_id = %node_id, "fetching node status");
    // TODO: Implement node status lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}
