use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use sqlx::PgPool;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::config::ApiServiceConfig;
use crate::middleware::auth::auth_middleware;
use crate::middleware::request_id::request_id_middleware;
use crate::middleware::tenant::tenant_middleware;
use crate::middleware::tracing::tracing_middleware;
use crate::routes::health::{liveness, readiness};
use crate::routes::v1::placeholder::api_v1_index;

/// Shared application state available to all handlers.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Database connection pool.
    pub db_pool: PgPool,
    /// The API service configuration.
    pub config: Arc<ApiServiceConfig>,
}

/// Build the complete Axum application with all routes and middleware.
pub fn build_app(state: AppState) -> Router {
    // ─── CORS Layer ─────────────────────────────────────────────────────
    let cors_layer = if state.config.cors_enabled {
        let origins: Vec<_> = state
            .config
            .cors_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();

        if origins.is_empty() {
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
        } else {
            CorsLayer::new()
                .allow_origin(origins)
                .allow_methods(Any)
                .allow_headers(Any)
        }
    } else {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    // ─── Health Routes (no auth required) ───────────────────────────────
    let health_routes = Router::new()
        .route("/live", get(liveness))
        .route("/ready", get(readiness));

    // ─── V1 API Routes (auth required) ─────────────────────────────────
    let v1_routes = Router::new()
        .route("/", get(api_v1_index))
        // Future modules will be added here:
        // .route("/auth/login", post(auth_login))
        // .route("/users", get(list_users))
        // .route("/tenants", get(list_tenants))
        ;

    // ─── Main Router ───────────────────────────────────────────────────
    Router::new()
        // Health checks are at the top level (no auth).
        .nest("/health", health_routes)
        // V1 API routes require authentication.
        .nest("/api/v1", v1_routes)
        // Global middleware stack (executed bottom-to-top).
        .layer(
            ServiceBuilder::new()
                .layer(axum::middleware::from_fn(request_id_middleware))
                .layer(axum::middleware::from_fn(tracing_middleware))
                .layer(axum::middleware::from_fn(auth_middleware))
                .layer(axum::middleware::from_fn(tenant_middleware))
                .layer(TraceLayer::new_for_http())
                .layer(cors_layer),
        )
        .with_state(state)
}
