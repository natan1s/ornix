use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Tenant management routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tenants).post(create_tenant))
        .route("/{tenant_id}", get(get_tenant).delete(delete_tenant))
}

/// Query parameters for listing tenants.
#[derive(Debug, Deserialize)]
pub struct ListTenantsQuery {
    /// Optional filter by tenant slug.
    #[allow(dead_code)]
    pub slug: Option<String>,
    /// Page number (1-indexed).
    #[allow(dead_code)]
    pub page: Option<u32>,
    /// Items per page.
    #[allow(dead_code)]
    pub per_page: Option<u32>,
}

/// A tenant summary returned in list responses.
#[derive(Debug, Serialize)]
pub struct TenantSummary {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub isolation_level: String,
    pub status: String,
}

/// Request body for creating a new tenant.
#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    /// The tenant's display name.
    pub name: String,
    /// The tenant's URL slug.
    pub slug: String,
    /// The desired isolation level.
    #[allow(dead_code)]
    pub isolation_level: Option<String>,
}

/// List all tenants.
async fn list_tenants(
    State(_state): State<AppState>,
    Query(_query): Query<ListTenantsQuery>,
) -> impl IntoResponse {
    // TODO: Implement tenant listing from database.
    let tenants: Vec<TenantSummary> = vec![];
    Json(tenants)
}

/// Create a new tenant.
async fn create_tenant(
    State(_state): State<AppState>,
    Json(body): Json<CreateTenantRequest>,
) -> impl IntoResponse {
    tracing::info!(name = %body.name, slug = %body.slug, "creating tenant");
    // TODO: Implement tenant creation.
    (StatusCode::CREATED, Json(serde_json::json!({ "status": "created" })))
}

/// Get a single tenant by ID.
async fn get_tenant(
    State(_state): State<AppState>,
    axum::extract::Path(tenant_id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    tracing::debug!(tenant_id = %tenant_id, "fetching tenant");
    // TODO: Implement tenant lookup.
    (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "not found" })))
}

/// Delete a tenant.
async fn delete_tenant(
    State(_state): State<AppState>,
    axum::extract::Path(tenant_id): axum::extract::Path<Uuid>,
) -> impl IntoResponse {
    tracing::info!(tenant_id = %tenant_id, "deleting tenant");
    // TODO: Implement tenant deletion.
    (StatusCode::NO_CONTENT, ())
}
