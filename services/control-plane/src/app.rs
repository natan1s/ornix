use axum::Router;
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::routes;
use crate::state::AppState;

/// Build the control plane Axum router.
pub fn build_app(state: AppState) -> Router {
    let api_routes = Router::new()
        .nest("/tenants", routes::tenants::router())
        .nest("/deployments", routes::deployments::router())
        .nest("/nodes", routes::nodes::router())
        .nest("/releases", routes::releases::router())
        .nest("/features", routes::features::router());

    Router::new()
        .route("/health", get(health))
        .nest("/api/v1", api_routes)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// Health check endpoint.
async fn health() -> &'static str {
    "ok"
}
