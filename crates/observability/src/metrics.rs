use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// A simple metrics registry for tracking application metrics.
///
/// In a production system, this would integrate with Prometheus or
/// OpenTelemetry metrics. For now, it provides a simple in-memory
/// counter/gauge mechanism.
#[derive(Debug, Clone)]
pub struct MetricsRegistry {
    inner: Arc<MetricsInner>,
}

#[derive(Debug, Default)]
struct MetricsInner {
    /// Total number of HTTP requests.
    request_count: AtomicU64,
    /// Number of active connections.
    active_connections: AtomicU64,
    /// Total number of database queries.
    db_query_count: AtomicU64,
    /// Total request duration in microseconds.
    total_request_duration_us: AtomicU64,
    /// Total DB query duration in microseconds.
    total_db_query_duration_us: AtomicU64,
}

impl MetricsRegistry {
    /// Create a new metrics registry.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(MetricsInner::default()),
        }
    }

    /// Get the total number of HTTP requests.
    pub fn request_count(&self) -> u64 {
        self.inner.request_count.load(Ordering::Relaxed)
    }

    /// Get the number of active connections.
    pub fn active_connections(&self) -> u64 {
        self.inner.active_connections.load(Ordering::Relaxed)
    }

    /// Get the total number of database queries.
    pub fn db_query_count(&self) -> u64 {
        self.inner.db_query_count.load(Ordering::Relaxed)
    }

    /// Increment the request counter.
    pub fn increment_request_count(&self) {
        self.inner.request_count.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment the active connections counter.
    pub fn increment_active_connections(&self) {
        self.inner.active_connections.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrement the active connections counter.
    pub fn decrement_active_connections(&self) {
        self.inner.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    /// Increment the DB query counter.
    pub fn increment_db_query_count(&self) {
        self.inner.db_query_count.fetch_add(1, Ordering::Relaxed);
    }
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Record the duration of an HTTP request.
///
/// This is intended to be used with a timer guard:
/// ```ignore
/// let start = Instant::now();
/// // ... handle request ...
/// record_request_duration(&registry, start);
/// ```
pub fn record_request_duration(registry: &MetricsRegistry, start: Instant) {
    let duration_us = start.elapsed().as_micros() as u64;
    registry
        .inner
        .total_request_duration_us
        .fetch_add(duration_us, Ordering::Relaxed);
    registry.increment_request_count();
}

/// Record the number of active connections.
///
/// Call this when a new connection is established.
pub fn record_active_connections(registry: &MetricsRegistry, count: u64) {
    registry
        .inner
        .active_connections
        .store(count, Ordering::Relaxed);
}

/// Record the duration of a database query.
///
/// This is intended to be used with a timer guard:
/// ```ignore
/// let start = Instant::now();
/// // ... execute query ...
/// record_db_query_duration(&registry, start);
/// ```
pub fn record_db_query_duration(registry: &MetricsRegistry, start: Instant) {
    let duration_us = start.elapsed().as_micros() as u64;
    registry
        .inner
        .total_db_query_duration_us
        .fetch_add(duration_us, Ordering::Relaxed);
    registry.increment_db_query_count();
}
