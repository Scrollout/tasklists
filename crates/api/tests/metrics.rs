//! Metrics (constitution Principles VII and VIII): label values are bounded, so requests with
//! arbitrary HTTP methods cannot grow the series set without limit.

mod common;

use common::{
    Injected, TestServer, UNREACHABLE_DATABASE_URL, client, empty_static_dir, state, test_config,
};
use reqwest::Method;

const REQUESTS_METRIC: &str = "http_requests_total";
/// Distinct extension methods sent after the first one.
const EXTRA_METHODS: usize = 20;

fn extension_method(index: usize) -> Method {
    Method::from_bytes(format!("PROBE{index}").as_bytes()).unwrap()
}

async fn request_series(server: &TestServer) -> Vec<String> {
    let body = client()
        .get(server.url("/metrics"))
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
    let before = request_series(&server).await;

    for index in 1..=EXTRA_METHODS {
        client()
            .request(extension_method(index), server.url("/"))
            .send()
            .await
            .unwrap();
    }
    let after = request_series(&server).await;

    assert!(
        after.iter().all(|series| !series.contains("PROBE")),
        "raw methods leaked into labels: {after:?}"
    );
    assert_eq!(before.len(), after.len(), "series grew: {after:?}");
}
