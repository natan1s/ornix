use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::Serialize;
use sqlx::PgPool;

use crate::AppState;

/// Health check response body.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    /// The service name.
    pub service: String,
    /// The service version.
    pub version: String,
    /// The current status.
    pub status: String,
}

/// Liveness probe: `GET /health/live`
///
/// Returns 200 if the service process is alive and responsive.
/// This is used by Kubernetes to know whether to restart the pod.
pub async fn liveness() -> impl IntoResponse {
    let body = HealthResponse {
        service: "ornix-api".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        status: "alive".to_string(),
    };

    tracing::debug!("liveness probe called");
    (StatusCode::OK, axum::Json(body))
}

/// Readiness probe: `GET /health/ready`
///
/// Returns 200 if the service is ready to accept traffic (i.e. the
/// database is reachable). Returns 503 if the database is not available.
/// This is used by Kubernetes to know whether to route traffic to this pod.
pub async fn readiness(State(state): State<AppState>) -> impl IntoResponse {
    let db_ready = check_database(&state.db_pool).await;

    if db_ready {
        let body = HealthResponse {
            service: "ornix-api".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            status: "ready".to_string(),
        };
        (StatusCode::OK, axum::Json(body))
    } else {
        let body = HealthResponse {
            service: "ornix-api".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            status: "not_ready".to_string(),
        };
        (StatusCode::SERVICE_UNAVAILABLE, axum::Json(body))
    }
}

/// Check if the database is reachable.
async fn check_database(pool: &PgPool) -> bool {
    match sqlx::query("SELECT 1").execute(pool).await {
        Ok(_) => true,
        Err(e) => {
            tracing::error!(error = %e, "database health check failed");
            false
        },
    }
}
