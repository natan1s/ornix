use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

/// Axum middleware that creates a tracing span for each incoming request.
///
/// The span includes the HTTP method, path, and (once available) the
/// request ID, making it easy to correlate logs across services.
pub async fn tracing_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let path = uri.path().to_string();

    // Try to extract the request ID from extensions.
    let request_id = req
        .extensions()
        .get::<crate::extractors::RequestId>()
        .map(|rid| rid.0.clone())
        .unwrap_or_default();

    let span = tracing::info_span!(
        "http_request",
        method = %method,
        path = %path,
        request_id = %request_id,
    );

    // Run the handler within the span.
    let guard = span.enter();
    let response = next.run(req).await;
    drop(guard);

    // Record the status code in the span.
    let status = response.status();
    tracing::info!(
        status = %status.as_u16(),
        "request completed"
    );

    response
}
