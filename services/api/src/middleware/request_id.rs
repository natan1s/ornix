use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

/// The header name for the request ID.
const REQUEST_ID_HEADER: &str = "x-request-id";

/// Axum middleware that generates or propagates a request ID.
///
/// If the incoming request already has an `x-request-id` header, it is
/// preserved. Otherwise, a new UUID v7 is generated and set as the header.
/// The request ID is also stored in the request extensions for downstream
/// extractors and handlers to use.
pub async fn request_id_middleware(mut req: Request, next: Next) -> Response {
    // Check if the request already has a request ID header.
    let request_id = req
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::now_v7().to_string());

    tracing::debug!(request_id = %request_id, "request started");

    // Store the request ID in extensions.
    req.extensions_mut()
        .insert(crate::extractors::RequestId(request_id.clone()));

    // Ensure the request ID is in the request headers.
    if req.headers().get(REQUEST_ID_HEADER).is_none() {
        req.headers_mut().insert(
            REQUEST_ID_HEADER,
            HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static("")),
        );
    }

    let mut response = next.run(req).await;

    // Propagate the request ID to the response headers.
    if let Ok(header_value) = HeaderValue::from_str(&request_id) {
        response
            .headers_mut()
            .insert(REQUEST_ID_HEADER, header_value);
    }

    tracing::debug!(request_id = %request_id, "request completed");

    response
}
