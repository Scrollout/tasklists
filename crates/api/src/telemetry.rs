//! Structured JSON logs on stdout with a request ID per request, and Prometheus metrics at
//! `/metrics`: request rate, errors, latency, and resident memory (Principle VIII).

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use axum::extract::{MatchedPath, Request};
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};
use tracing_subscriber::EnvFilter;

/// Header carrying the request ID (generated when absent).
pub const REQUEST_ID_HEADER: &str = "x-request-id";

const REQUESTS_TOTAL: &str = "http_requests_total";
const REQUEST_DURATION: &str = "http_request_duration_seconds";
const RESIDENT_MEMORY: &str = "process_resident_memory_bytes";
/// Latency histogram buckets, in seconds (budget: p95 ≤ 25 ms, p99 ≤ 100 ms).
const DURATION_BUCKETS: &[f64] = &[
    0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0,
];
const BYTES_PER_KIB: f64 = 1024.0;

/// How often the recorder folds histogram samples into buckets. Without it, samples pile up
/// until `/metrics` is scraped (Principle VII: memory stays flat without a scraper).
pub const UPKEEP_INTERVAL: Duration = Duration::from_secs(5);

/// Installs the JSON log subscriber. `filter` is the validated `LOG_LEVEL`.
pub fn init_logging(filter: &str) {
    let _ = tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::new(filter))
        .with_current_span(true)
        .with_span_list(false)
        .with_writer(std::io::stdout)
        .try_init();
}

/// The process-wide metrics recorder (installed once).
pub fn metrics_handle() -> PrometheusHandle {
    static HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();
    HANDLE
        .get_or_init(|| {
            let recorder = PrometheusBuilder::new()
                .set_buckets_for_metric(
                    Matcher::Full(REQUEST_DURATION.to_owned()),
                    DURATION_BUCKETS,
                )
                .map_or_else(
                    |_| PrometheusBuilder::new().build_recorder(),
                    PrometheusBuilder::build_recorder,
                );
            let handle = recorder.handle();
            let _ = metrics::set_global_recorder(recorder);
            handle
        })
        .clone()
}

/// Calls `upkeep` once at start and then every `interval`, forever.
pub async fn run_upkeep(interval: Duration, mut upkeep: impl FnMut()) {
    let mut ticks = tokio::time::interval(interval);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        upkeep();
    }
}

/// Starts the recorder's periodic upkeep as a background task.
pub fn spawn_upkeep() {
    let handle = metrics_handle();
    tokio::spawn(run_upkeep(UPKEEP_INTERVAL, move || handle.run_upkeep()));
}

/// Middleware: counts requests by method, route, and status, and records latency.
pub async fn record_metrics(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = method_label(request.method());
    let route = route_label(&request);
    let response = next.run(request).await;
    let status = response.status().as_u16().to_string();
    metrics::counter!(
        REQUESTS_TOTAL,
        "method" => method.clone(),
        "route" => route.clone(),
        "status" => status
    )
    .increment(1);
    metrics::histogram!(REQUEST_DURATION, "method" => method, "route" => route)
        .record(started.elapsed().as_secs_f64());
    response
}

/// Label for a request's route: the matched template (e.g. `/api/v1/lists/{listId}`), never the
/// path, so list IDs (access secrets, FR-022) stay out of logs and metrics; `unmatched` otherwise.
fn route_label(request: &Request) -> String {
    request.extensions().get::<MatchedPath>().map_or_else(
        || UNMATCHED_ROUTE.to_owned(),
        |path| path.as_str().to_owned(),
    )
}

/// Route label for requests no route matched (static files and the SPA fallback).
const UNMATCHED_ROUTE: &str = "unmatched";

/// Methods labeled by name; any other method is labeled `other`.
const LABELED_METHODS: [Method; 9] = [
    Method::GET,
    Method::HEAD,
    Method::POST,
    Method::PUT,
    Method::DELETE,
    Method::PATCH,
    Method::OPTIONS,
    Method::CONNECT,
    Method::TRACE,
];
/// Label for any method outside [`LABELED_METHODS`].
const OTHER_METHOD: &str = "other";

/// Label for a request method: the standard methods by name, any other method as `other`, so
/// clients cannot create series without limit (Principle VII).
fn method_label(method: &Method) -> String {
    if LABELED_METHODS.contains(method) {
        method.as_str().to_owned()
    } else {
        OTHER_METHOD.to_owned()
    }
}

/// Resident set size from `/proc/self/status` (`VmRSS`, in KiB), if available.
fn resident_memory_bytes() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * BYTES_PER_KIB)
}

/// `GET /metrics` in the Prometheus text format.
pub async fn metrics_endpoint() -> Response {
    // File I/O stays off the async worker threads (Principle VII).
    let resident = tokio::task::spawn_blocking(resident_memory_bytes)
        .await
        .ok()
        .flatten();
    if let Some(bytes) = resident {
        metrics::gauge!(RESIDENT_MEMORY).set(bytes);
    }
    let mut response = metrics_handle().render().into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
    );
    response
}

/// The span for one request: method, route template, and request ID, carried by every log line.
/// The path is not logged: it can contain a list ID.
pub fn request_span(request: &Request) -> tracing::Span {
    let request_id = request
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    tracing::info_span!(
        "request",
        method = %request.method(),
        route = %route_label(request),
        request_id = %request_id,
    )
}
