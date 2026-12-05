//! Boundary regressions: every malformed path parameter and every non-object body gets the
//! same `malformed-request` problem (FR-012, FR-013). No database is needed: all of these are
//! rejected before storage.

mod common;

use api::problem_types;
use common::{
    Injected, TestServer, UNREACHABLE_DATABASE_URL, client, empty_static_dir, key, problem, state,
    test_config,
};

const LIST: &str = "3f2b8c1e-5d4a-4c7e-9b1f-2a6d8e0c4b19";
const TASK: &str = "9a1c7e52-0b3d-4f68-8e21-5c7d4b9a0e13";

async fn server() -> (TestServer, Injected, tempfile::TempDir) {
    let dir = empty_static_dir();
    let injected = Injected::seeded(5001);
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    (
        TestServer::start(state(config, &injected)).await,
        injected,
        dir,
    )
}

async fn assert_malformed(response: reqwest::Response, what: &str) {
    assert_eq!(response.status(), 400, "{what}");
    assert_eq!(
        problem(response).await["type"],
        problem_types::MALFORMED_REQUEST.uri,
        "{what}"
    );
}

#[tokio::test]
async fn non_utf8_get_list_id_is_a_malformed_request_problem() {
    let (server, _injected, _dir) = server().await;
    let response = client()
        .get(server.url("/api/v1/lists/%FF"))
        .send()
        .await
        .unwrap();
    assert_malformed(response, "GET /lists/%FF").await;
}

#[tokio::test]
async fn non_utf8_add_task_list_id_is_a_malformed_request_problem() {
    let (server, injected, _dir) = server().await;
    let response = client()
        .post(server.url("/api/v1/lists/%FF/tasks"))
        .header("idempotency-key", key(&injected))
        .json(&serde_json::json!({ "title": "x" }))
        .send()
        .await
        .unwrap();
    assert_malformed(response, "POST /lists/%FF/tasks").await;
}

#[tokio::test]
async fn non_utf8_status_path_ids_are_malformed_request_problems() {
    let (server, injected, _dir) = server().await;
    for path in [
        format!("/api/v1/lists/%FF/tasks/{TASK}/status"),
        format!("/api/v1/lists/{LIST}/tasks/%FF/status"),
    ] {
        let response = client()
            .put(server.url(&path))
            .header("idempotency-key", key(&injected))
            .header("if-match", "\"1\"")
            .json(&serde_json::json!({ "status": "done" }))
            .send()
            .await
            .unwrap();
        assert_malformed(response, &path).await;
    }
}

#[tokio::test]
async fn create_list_rejects_a_one_element_array_body() {
    let (server, injected, _dir) = server().await;
    let response = client()
        .post(server.url("/api/v1/lists"))
        .header("idempotency-key", key(&injected))
        .json(&serde_json::json!(["Groceries"]))
        .send()
        .await
        .unwrap();
    assert_malformed(response, "POST /lists with an array").await;
}

#[tokio::test]
async fn set_status_rejects_a_one_element_array_body() {
    let (server, injected, _dir) = server().await;
    let response = client()
        .put(server.url(&format!("/api/v1/lists/{LIST}/tasks/{TASK}/status")))
        .header("idempotency-key", key(&injected))
        .header("if-match", "\"1\"")
        .json(&serde_json::json!(["done"]))
        .send()
        .await
        .unwrap();
    assert_malformed(response, "PUT status with an array").await;
}
