use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Feature flag management routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_features).post(create_feature))
        .route("/{feature_key}", get(get_feature).put(update_feature))
}

/// A feature flag.
#[derive(Debug, Serialize)]
pub struct FeatureFlag {
    pub key: String,
    pub description: String,
    pub enabled: bool,
    pub tenant_id: Option<Uuid>,
}

/// Request body for creating a feature flag.
#[derive(Debug, Deserialize)]
pub struct CreateFeatureRequest {
    pub key: String,
    #[allow(dead_code)]
    pub description: String,
    #[allow(dead_code)]
    pub enabled: bool,
}

/// Request body for updating a feature flag.
#[derive(Debug, Deserialize)]
pub struct UpdateFeatureRequest {
    pub enabled: bool,
    #[allow(dead_code)]
    pub description: Option<String>,
}

/// List feature flags.
async fn list_features(State(_state): State<AppState>) -> impl IntoResponse {
    // TODO: Implement feature flag listing.
    let features: Vec<FeatureFlag> = vec![];
    Json(features)
}

/// Create a new feature flag.
async fn create_feature(
    State(_state): State<AppState>,
    Json(body): Json<CreateFeatureRequest>,
) -> impl IntoResponse {
    tracing::info!(key = %body.key, "creating feature flag");
    // TODO: Implement feature flag creation.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "created" })))
}

/// Get a feature flag by key.
async fn get_feature(
    State(_state): State<AppState>,
    axum::extract::Path(feature_key): axum::extract::Path<String>,
) -> impl IntoResponse {
    tracing::debug!(key = %feature_key, "fetching feature flag");
    // TODO: Implement feature flag lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Update a feature flag.
async fn update_feature(
    State(_state): State<AppState>,
    axum::extract::Path(feature_key): axum::extract::Path<String>,
    Json(body): Json<UpdateFeatureRequest>,
) -> impl IntoResponse {
    tracing::info!(key = %feature_key, enabled = body.enabled, "updating feature flag");
    // TODO: Implement feature flag update.
    (StatusCode::OK, Json(serde_json::json!({ "status": "updated" })))
}
