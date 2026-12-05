//! HTTP: mark a task done or open (FR-017 to FR-020, FR-024; research R4, R7).

mod common;

use std::sync::atomic::{AtomicU32, Ordering};

use api::problem_types;
use common::{
    Injected, TestServer, client, empty_static_dir, key, problem, shared_database_url,
    start_migrated_postgres, state, test_config,
};
use domain::Version;
use serde_json::{Value, json};
use testkit::{a_malformed_id, list_title_text, task_title_text};

const IP_HEADER_NAME: &str = "X-Forwarded-For";
const IP_HEADER: (&str, &str) = ("RATE_LIMIT_CLIENT_IP_HEADER", IP_HEADER_NAME);
const DONE: &str = "done";
const OPEN: &str = "open";

struct Fixture {
    server: TestServer,
    injected: Injected,
    max_changes: usize,
    _dir: tempfile::TempDir,
    next_address: AtomicU32,
}

impl Fixture {
    async fn new(seed: u64) -> Self {
        Self::on(&shared_database_url().await, seed).await
    }

    async fn on(database_url: &str, seed: u64) -> Self {
        let dir = empty_static_dir();
        let injected = Injected::seeded(seed);
        let config = test_config(database_url, dir.path(), &[IP_HEADER]);
        let max_changes = config.rate_limit_max_changes;
        let server = TestServer::start(state(config, &injected)).await;
        Self {
            server,
            injected,
            max_changes,
            _dir: dir,
            next_address: AtomicU32::new(1),
        }
    }

    /// A fresh client address, so setup never reaches the rate limit.
    fn address(&self) -> String {
        std::net::Ipv4Addr::from(self.next_address.fetch_add(1, Ordering::Relaxed)).to_string()
    }

    async fn post(&self, path: &str, body: &Value) -> Value {
        let response = client()
            .post(self.server.url(path))
            .header(IP_HEADER_NAME, self.address())
            .header("idempotency-key", key(&self.injected))
            .json(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 201);
        response.json().await.unwrap()
    }

    /// A stored list with one open task at version 1.
    async fn task(&self) -> Value {
        let list = self
            .post("/api/v1/lists", &json!({ "title": list_title_text() }))
            .await;
        let list_id = list["id"].as_str().unwrap();
        self.post(
            &format!("/api/v1/lists/{list_id}/tasks"),
            &json!({ "title": task_title_text() }),
        )
        .await
    }

    fn status_url(&self, task: &Value) -> String {
        self.server.url(&format!(
            "/api/v1/lists/{}/tasks/{}/status",
            task["listId"].as_str().unwrap(),
            task["id"].as_str().unwrap()
        ))
    }

    /// A status change request with a new key from a fresh address; headers are added by the
    /// caller.
    fn put(&self, url: &str, status: &str) -> reqwest::RequestBuilder {
        client()
            .put(url)
            .header(IP_HEADER_NAME, self.address())
            .json(&json!({ "status": status }))
    }

    async fn set(&self, task: &Value, status: &str, version: &Value) -> reqwest::Response {
        self.put(&self.status_url(task), status)
            .header("idempotency-key", key(&self.injected))
            .header("if-match", if_match(version))
            .send()
            .await
            .unwrap()
    }

    /// The task as stored, read through `GET /api/v1/lists/{listId}`.
    async fn read(&self, task: &Value) -> Value {
        let list: Value = client()
            .get(self.server.url(&format!(
                "/api/v1/lists/{}",
                task["listId"].as_str().unwrap()
            )))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        list["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|stored| stored["id"] == task["id"])
            .unwrap()
            .clone()
    }
}

/// `If-Match` for a task version: the version as a quoted string.
fn if_match(version: &Value) -> String {
    format!("\"{}\"", version.as_u64().unwrap())
}

fn next(version: &Value) -> Value {
    Value::from(version.as_u64().unwrap() + 1)
}

#[tokio::test]
async fn us2_01_02_mark_done_returns_200_with_version_plus_1_and_is_stored() {
    let fx = Fixture::new(4001).await;
    let task = fx.task().await;
    let response = fx.set(&task, DONE, &task["version"]).await;
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "application/json");
    let done: Value = response.json().await.unwrap();
    assert_eq!(done["status"], DONE);
    assert_eq!(done["version"], next(&task["version"]));
    for field in ["id", "listId", "title", "position"] {
        assert_eq!(done[field], task[field], "{field} is unchanged");
    }
    // After reload (US2-2).
    assert_eq!(fx.read(&task).await, done);
}

#[tokio::test]
async fn us2_03_mark_open_again() {
    let fx = Fixture::new(4002).await;
    let task = fx.task().await;
    let done: Value = fx
        .set(&task, DONE, &task["version"])
        .await
        .json()
        .await
        .unwrap();
    let response = fx.set(&task, OPEN, &done["version"]).await;
    assert_eq!(response.status(), 200);
    let open: Value = response.json().await.unwrap();
    assert_eq!(open["status"], OPEN);
    assert_eq!(open["version"], next(&done["version"]));
    assert_eq!(fx.read(&task).await, open);
}

#[tokio::test]
async fn us2_04_stale_if_match_is_412_task_changed_with_the_current_task() {
    let fx = Fixture::new(4003).await;
    let task = fx.task().await;
    let first: Value = fx
        .set(&task, DONE, &task["version"])
        .await
        .json()
        .await
        .unwrap();
    let second = fx.set(&task, DONE, &task["version"]).await;
    assert_eq!(second.status(), 412);
    let body = problem(second).await;
    assert_eq!(body["type"], problem_types::TASK_CHANGED.uri);
    assert_eq!(body["status"], 412);
    assert_eq!(body["currentTask"], first);
    assert_eq!(fx.read(&task).await, first);
}

#[tokio::test]
async fn us2_05_changed_and_changed_back_is_still_412() {
    let fx = Fixture::new(4004).await;
    let task = fx.task().await;
    let done: Value = fx
        .set(&task, DONE, &task["version"])
        .await
        .json()
        .await
        .unwrap();
    let open: Value = fx
        .set(&task, OPEN, &done["version"])
        .await
        .json()
        .await
        .unwrap();
    let late = fx.set(&task, DONE, &task["version"]).await;
    assert_eq!(late.status(), 412);
    let body = problem(late).await;
    assert_eq!(body["currentTask"], open);
    assert_eq!(fx.read(&task).await["status"], OPEN);
}

/// `Version::MAX` is a valid `If-Match` (not `400`); a task far below it reads as stale.
#[tokio::test]
async fn largest_version_in_if_match_is_412_not_400() {
    let fx = Fixture::new(4014).await;
    let task = fx.task().await;
    let response = fx.set(&task, DONE, &json!(Version::MAX.get())).await;
    assert_eq!(response.status(), 412);
    let body = problem(response).await;
    assert_eq!(body["type"], problem_types::TASK_CHANGED.uri);
    assert_eq!(body["currentTask"], task);
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn missing_if_match_is_428() {
    let fx = Fixture::new(4005).await;
    let task = fx.task().await;
    let response = fx
        .put(&fx.status_url(&task), DONE)
        .header("idempotency-key", key(&fx.injected))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 428);
    assert_eq!(
        problem(response).await["type"],
        problem_types::PRECONDITION_REQUIRED.uri
    );
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn malformed_if_match_is_400() {
    let fx = Fixture::new(4006).await;
    let task = fx.task().await;
    let version = task["version"].as_u64().unwrap();
    let malformed = [
        version.to_string(),
        format!("W/\"{version}\""),
        "\"0\"".to_owned(),
        "\"-1\"".to_owned(),
        "\"\"".to_owned(),
        "\"x\"".to_owned(),
        format!("\"{}\"", u64::from(Version::MAX.get()) + 1),
        format!("\"{}\"", u32::MAX),
        format!("\"{version}\", \"{version}\""),
        "*".to_owned(),
    ];
    for value in malformed {
        let response = fx
            .put(&fx.status_url(&task), DONE)
            .header("idempotency-key", key(&fx.injected))
            .header("if-match", &value)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400, "If-Match: {value}");
        assert_eq!(
            problem(response).await["type"],
            problem_types::MALFORMED_REQUEST.uri,
            "If-Match: {value}"
        );
    }
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn missing_idempotency_key_is_400() {
    let fx = Fixture::new(4007).await;
    let task = fx.task().await;
    let response = fx
        .put(&fx.status_url(&task), DONE)
        .header("if-match", if_match(&task["version"]))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 400);
    assert_eq!(
        problem(response).await["type"],
        problem_types::IDEMPOTENCY_KEY_MISSING.uri
    );
}

/// Validation order of a status change (research R4): the `Idempotency-Key`, then the body,
/// then the path IDs, then `If-Match`. A request with several faults reports the first.
#[tokio::test]
async fn a_bad_body_without_if_match_is_400_not_428() {
    let fx = Fixture::new(4015).await;
    let task = fx.task().await;
    let response = fx
        .put(&fx.status_url(&task), "closed")
        .header("idempotency-key", key(&fx.injected))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 400);
    assert_eq!(
        problem(response).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn a_malformed_id_without_if_match_is_400_not_428() {
    let fx = Fixture::new(4016).await;
    let mut task = fx.task().await;
    task["id"] = Value::from(a_malformed_id());
    let response = fx
        .put(&fx.status_url(&task), DONE)
        .header("idempotency-key", key(&fx.injected))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 400);
    assert_eq!(
        problem(response).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );
}

#[tokio::test]
async fn a_second_idempotency_key_is_400() {
    let fx = Fixture::new(4017).await;
    let task = fx.task().await;
    let response = fx
        .put(&fx.status_url(&task), DONE)
        .header("idempotency-key", key(&fx.injected))
        .header("idempotency-key", key(&fx.injected))
        .header("if-match", if_match(&task["version"]))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 400);
    let body = problem(response).await;
    assert_eq!(body["type"], problem_types::MALFORMED_REQUEST.uri);
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn unknown_status_or_field_is_400() {
    let fx = Fixture::new(4008).await;
    let task = fx.task().await;
    for body in [
        json!({ "status": "closed" }),
        json!({ "status": DONE, "title": task_title_text() }),
        json!({}),
    ] {
        let response = client()
            .put(fx.status_url(&task))
            .header(IP_HEADER_NAME, fx.address())
            .header("idempotency-key", key(&fx.injected))
            .header("if-match", if_match(&task["version"]))
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400, "body {body}");
        assert_eq!(
            problem(response).await["type"],
            problem_types::MALFORMED_REQUEST.uri
        );
    }
}

#[tokio::test]
async fn unknown_task_is_404_task_not_found() {
    let fx = Fixture::new(4009).await;
    let task = fx.task().await;
    let other = fx.task().await;
    let unknown_task = domain::ports::TaskIdGenerator::next_task_id(fx.injected.ids.as_ref());
    let unknown_list = domain::ports::ListIdGenerator::next_list_id(fx.injected.ids.as_ref());
    let targets = [
        json!({ "listId": task["listId"], "id": unknown_task.to_string() }),
        json!({ "listId": unknown_list.to_string(), "id": task["id"] }),
        json!({ "listId": other["listId"], "id": task["id"] }),
    ];
    for target in targets {
        let response = fx
            .put(&fx.status_url(&target), DONE)
            .header("idempotency-key", key(&fx.injected))
            .header("if-match", if_match(&task["version"]))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 404, "target {target}");
        assert_eq!(
            problem(response).await["type"],
            problem_types::TASK_NOT_FOUND.uri
        );
    }
    assert_eq!(fx.read(&task).await, task);
}

#[tokio::test]
async fn malformed_ids_are_400() {
    let fx = Fixture::new(4010).await;
    let task = fx.task().await;
    for target in [
        json!({ "listId": a_malformed_id(), "id": task["id"] }),
        json!({ "listId": task["listId"], "id": a_malformed_id() }),
    ] {
        let response = fx
            .put(&fx.status_url(&target), DONE)
            .header("idempotency-key", key(&fx.injected))
            .header("if-match", if_match(&task["version"]))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 400, "target {target}");
        assert_eq!(
            problem(response).await["type"],
            problem_types::MALFORMED_REQUEST.uri
        );
    }
}

#[tokio::test]
async fn replay_after_a_lost_response_returns_the_same_200() {
    let fx = Fixture::new(4011).await;
    let task = fx.task().await;
    let idempotency_key = key(&fx.injected);
    let send = || {
        fx.put(&fx.status_url(&task), DONE)
            .header("idempotency-key", &idempotency_key)
            .header("if-match", if_match(&task["version"]))
            .send()
    };
    let first = send().await.unwrap();
    assert_eq!(first.status(), 200);
    let first: Value = first.json().await.unwrap();
    let second = send().await.unwrap();
    assert_eq!(second.status(), 200);
    assert_eq!(second.json::<Value>().await.unwrap(), first);
    assert_eq!(fx.read(&task).await["version"], next(&task["version"]));
}

/// Research R3: the same key and body under a different `If-Match` is a different request.
#[tokio::test]
async fn same_key_with_a_different_if_match_is_422_key_reused() {
    let fx = Fixture::new(4021).await;
    let task = fx.task().await;
    let idempotency_key = key(&fx.injected);
    let send = |version: &Value| {
        fx.put(&fx.status_url(&task), DONE)
            .header("idempotency-key", &idempotency_key)
            .header("if-match", if_match(version))
            .send()
    };
    assert_eq!(send(&task["version"]).await.unwrap().status(), 200);
    let other_version = next(&next(&task["version"]));
    let reused = send(&other_version).await.unwrap();
    assert_eq!(reused.status(), 422);
    assert_eq!(
        problem(reused).await["type"],
        problem_types::IDEMPOTENCY_KEY_REUSED.uri
    );
}

#[tokio::test]
async fn us2_06_database_stopped_is_503_with_retry_after() {
    let postgres = start_migrated_postgres().await;
    let fx = Fixture::on(&postgres.url, 4012).await;
    let task = fx.task().await;
    postgres.container.stop().await.unwrap();
    let response = fx.set(&task, DONE, &task["version"]).await;
    assert_eq!(response.status(), 503);
    assert!(response.headers().contains_key("retry-after"));
    assert_eq!(
        problem(response).await["type"],
        problem_types::STORAGE_UNAVAILABLE.uri
    );
}

#[tokio::test]
async fn status_changes_count_toward_the_rate_limit() {
    let fx = Fixture::new(4013).await;
    let task = fx.task().await;
    let address = fx.address();
    let mut version = task["version"].clone();
    for _ in 0..fx.max_changes {
        let response = client()
            .put(fx.status_url(&task))
            .header(IP_HEADER_NAME, &address)
            .header("idempotency-key", key(&fx.injected))
            .header("if-match", if_match(&version))
            .json(&json!({ "status": DONE }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        version = response.json::<Value>().await.unwrap()["version"].clone();
    }
    let limited = client()
        .put(fx.status_url(&task))
        .header(IP_HEADER_NAME, &address)
        .header("idempotency-key", key(&fx.injected))
        .header("if-match", if_match(&version))
        .json(&json!({ "status": OPEN }))
        .send()
        .await
        .unwrap();
    assert_eq!(limited.status(), 429);
    assert_eq!(
        problem(limited).await["type"],
        problem_types::RATE_LIMITED.uri
    );
    assert_eq!(fx.read(&task).await["version"], version);
}
