//! RFC 9457 problem responses (constitution Principle VI; research R7, R12).

mod common;

use api::problem::Problem;
use api::problem_types::{self, ALL};
use axum::response::IntoResponse;
use common::{
    Injected, TestServer, UNREACHABLE_DATABASE_URL, client, empty_static_dir, key, problem, state,
    test_config,
};

#[tokio::test]
async fn every_problem_type_serializes_as_problem_json() {
    for problem_type in ALL {
        let response = Problem::new(problem_type).into_response();
        assert_eq!(response.status(), problem_type.status);
        assert_eq!(
            response.headers()["content-type"],
            "application/problem+json"
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["type"], problem_type.uri);
        assert_eq!(body["title"], problem_type.title);
        assert_eq!(body["status"], problem_type.status.as_u16());
        assert!(problem_type.uri.starts_with(problem_types::BASE_URI));
    }
}

async fn server() -> (TestServer, Injected, tempfile::TempDir, usize) {
    let dir = empty_static_dir();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let limit = config.request_body_limit_bytes;
    let injected = Injected::seeded(11);
    (
        TestServer::start(state(config, &injected)).await,
        injected,
        dir,
        limit,
    )
}

/// A JSON body of exactly `size` bytes with a blank title (rejected before storage).
fn blank_title_body(size: usize) -> String {
    let head = "{\"title\":\"\"}";
    format!("{head}{}", " ".repeat(size - head.len()))
}

#[tokio::test]
async fn body_over_the_limit_is_payload_too_large() {
    let (server, injected, _dir, limit) = server().await;
    let response = client()
        .post(server.url("/api/v1/lists"))
        .header("content-type", "application/json")
        .header("idempotency-key", key(&injected))
        .body(blank_title_body(limit + 1))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 413);
    assert_eq!(
        problem(response).await["type"],
        problem_types::PAYLOAD_TOO_LARGE.uri
    );
}

#[tokio::test]
async fn body_at_the_limit_is_not_rejected_for_size() {
    let (server, injected, _dir, limit) = server().await;
    let response = client()
        .post(server.url("/api/v1/lists"))
        .header("content-type", "application/json")
        .header("idempotency-key", key(&injected))
        .body(blank_title_body(limit))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 422);
    assert_eq!(
        problem(response).await["type"],
        problem_types::VALIDATION_FAILED.uri
    );
}

#[tokio::test]
async fn malformed_json_is_malformed_request() {
    let (server, injected, _dir, _) = server().await;
    let response = client()
        .post(server.url("/api/v1/lists"))
        .header("content-type", "application/json")
        .header("idempotency-key", key(&injected))
        .body("{\"title\":")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 400);
    assert_eq!(
        problem(response).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );
}
