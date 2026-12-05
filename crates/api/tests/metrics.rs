//! Metrics (constitution Principles VII and VIII): label values are bounded, so requests with
//! arbitrary HTTP methods cannot grow the series set without limit.

mod common;

use common::{
    Injected, TestServer, UNREACHABLE_DATABASE_URL, client, empty_static_dir, state, test_config,
};
use reqwest::Method;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const REQUESTS_METRIC: &str = "http_requests_total";
/// A UI build, so the public listener has its SPA fallback, as in the image.
const UI_INDEX: &str = "<!doctype html><title>UI fallback</title>";
/// Distinct extension methods sent after the first one.
const EXTRA_METHODS: usize = 20;

fn extension_method(index: usize) -> Method {
    Method::from_bytes(format!("PROBE{index}").as_bytes()).unwrap()
}

async fn request_series(server: &TestServer) -> Vec<String> {
    let body = client()
        .get(server.metrics_url("/metrics"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    body.lines()
        .filter(|line| line.starts_with(REQUESTS_METRIC))
        .map(|line| {
            line.split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// A request body limit small enough to exceed with a few bytes.
const SMALL_BODY_LIMIT: usize = 16;
/// A request timeout short enough to hit by sending no body.
const SHORT_REQUEST_TIMEOUT_MS: &str = "100";
const CREATE_LIST_ROUTE: &str = "/api/v1/lists";
const IDEMPOTENCY_KEY: &str = "0190c0de-0000-7000-8000-000000000001";

/// Series for non-standard methods only: tests in this binary run in parallel and add others.
async fn other_method_series(server: &TestServer) -> Vec<String> {
    let mut series = request_series(server).await;
    series.retain(|line| line.contains("method=\"other\""));
    series
}

fn has_series(series: &[String], method: &str, route: &str, status: &str) -> bool {
    let wanted = [
        format!("method=\"{method}\""),
        format!("route=\"{route}\""),
        format!("status=\"{status}\""),
    ];
    series
        .iter()
        .any(|line| wanted.iter().all(|label| line.contains(label)))
}

#[tokio::test]
async fn a_request_is_counted_with_route_and_status_labels() {
    let dir = empty_static_dir();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let server = TestServer::start(state(config, &Injected::seeded(42))).await;
    request_series(&server).await;

    let status = client()
        .get(server.url("/health/live"))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, 200);

    let series = request_series(&server).await;
    assert!(
        has_series(&series, "GET", "/health/live", "200"),
        "no labeled request counter: {series:?}"
    );
}

#[tokio::test]
async fn an_oversize_body_rejected_with_413_is_counted() {
    let dir = empty_static_dir();
    let limit = SMALL_BODY_LIMIT.to_string();
    let config = test_config(
        UNREACHABLE_DATABASE_URL,
        dir.path(),
        &[("REQUEST_BODY_LIMIT_BYTES", &limit)],
    );
    let server = TestServer::start(state(config, &Injected::seeded(43))).await;
    request_series(&server).await;

    let status = client()
        .post(server.url(CREATE_LIST_ROUTE))
        .header("content-type", "application/json")
        .body("x".repeat(SMALL_BODY_LIMIT + 1))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, 413);

    let series = request_series(&server).await;
    assert!(
        has_series(&series, "POST", CREATE_LIST_ROUTE, "413"),
        "413 not counted: {series:?}"
    );
}

#[tokio::test]
async fn a_request_timed_out_with_408_is_counted() {
    let dir = empty_static_dir();
    let config = test_config(
        UNREACHABLE_DATABASE_URL,
        dir.path(),
        &[("REQUEST_TIMEOUT_MS", SHORT_REQUEST_TIMEOUT_MS)],
    );
    let server = TestServer::start(state(config, &Injected::seeded(44))).await;
    request_series(&server).await;

    // Promise a body and never send it: the handler waits on it until the timeout.
    let address = server.base.trim_start_matches("http://");
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST {CREATE_LIST_ROUTE} HTTP/1.1\r\nHost: {address}\r\n\
         Content-Type: application/json\r\nIdempotency-Key: {IDEMPOTENCY_KEY}\r\n\
         Content-Length: 10\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    assert!(response.starts_with("HTTP/1.1 408"), "{response}");

    let series = request_series(&server).await;
    assert!(
        has_series(&series, "POST", CREATE_LIST_ROUTE, "408"),
        "408 not counted: {series:?}"
    );
}

#[tokio::test]
async fn arbitrary_methods_do_not_add_series() {
    let dir = empty_static_dir();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let server = TestServer::start(state(config, &Injected::seeded(41))).await;
    // The first scrape installs the recorder; requests before it are not counted.
    request_series(&server).await;

    client()
        .request(extension_method(0), server.url("/"))
        .send()
        .await
        .unwrap();
    let before = other_method_series(&server).await;

    for index in 1..=EXTRA_METHODS {
        client()
            .request(extension_method(index), server.url("/"))
            .send()
            .await
            .unwrap();
    }
    let after = other_method_series(&server).await;

    assert!(
        after.iter().all(|series| !series.contains("PROBE")),
        "raw methods leaked into labels: {after:?}"
    );
    assert_eq!(before.len(), after.len(), "series grew: {after:?}");
}

#[tokio::test]
async fn the_public_listener_does_not_serve_metrics() {
    let dir = empty_static_dir();
    std::fs::write(dir.path().join("index.html"), UI_INDEX).unwrap();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let server = TestServer::start(state(config, &Injected::seeded(45))).await;

    let response = client().get(server.url("/metrics")).send().await.unwrap();

    assert_eq!(response.status(), 404, "not the SPA fallback page");
    let body = response.text().await.unwrap();
    assert!(
        !body.contains(REQUESTS_METRIC),
        "metrics leaked on the public listener"
    );
    assert!(
        !body.contains(UI_INDEX),
        "the SPA fallback answered /metrics"
    );
}

#[tokio::test]
async fn the_metrics_listener_serves_only_metrics_as_utf8_text() {
    let dir = empty_static_dir();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let server = TestServer::start(state(config, &Injected::seeded(46))).await;

    let response = client()
        .get(server.metrics_url("/metrics"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        response.headers()["content-type"],
        "text/plain; version=0.0.4; charset=utf-8"
    );

    let other = client()
        .get(server.metrics_url("/health/live"))
        .send()
        .await
        .unwrap();
    assert_eq!(other.status(), 404);
}
