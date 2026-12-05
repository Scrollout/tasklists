//! HTTP: add a task (FR-005 to FR-008, FR-012, FR-015, FR-023; research R7).

mod common;

use api::problem_types;
use common::{
    Injected, TestServer, client, empty_static_dir, key, problem, shared_database_url, state,
    test_config,
};
use domain::{TaskList, TaskTitle};
use serde_json::{Value, json};
use testkit::{list_title_text, task_title_text, title_of_graphemes};

/// Every request gets its own client address, so setup never reaches the rate limit.
const IP_HEADER: (&str, &str) = ("RATE_LIMIT_CLIENT_IP_HEADER", "X-Forwarded-For");

struct Fixture {
    server: TestServer,
    injected: Injected,
    _dir: tempfile::TempDir,
    next_address: std::sync::atomic::AtomicU32,
}

impl Fixture {
    async fn new(seed: u64) -> Self {
        let url = shared_database_url().await;
        let dir = empty_static_dir();
        let injected = Injected::seeded(seed);
        let server = TestServer::start(state(
            test_config(&url, dir.path(), &[IP_HEADER]),
            &injected,
        ))
        .await;
        Self {
            server,
            injected,
            _dir: dir,
            next_address: std::sync::atomic::AtomicU32::new(1),
        }
    }

    fn address(&self) -> String {
        let n = self
            .next_address
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::net::Ipv4Addr::from(n).to_string()
    }

    async fn post(&self, path: &str, idempotency_key: &str, body: &Value) -> reqwest::Response {
        client()
            .post(self.server.url(path))
            .header("x-forwarded-for", self.address())
            .header("idempotency-key", idempotency_key)
            .json(body)
            .send()
            .await
            .unwrap()
    }

    async fn list(&self) -> String {
        let response = self
            .post(
                "/api/v1/lists",
                &key(&self.injected),
                &json!({ "title": list_title_text() }),
            )
            .await;
        assert_eq!(response.status(), 201);
        response.json::<Value>().await.unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    async fn add(&self, list: &str, title: &str) -> reqwest::Response {
        self.post(
            &format!("/api/v1/lists/{list}/tasks"),
            &key(&self.injected),
            &json!({ "title": title }),
        )
        .await
    }
}

#[tokio::test]
async fn us1_05_add_returns_201_open_version_1_at_the_next_position() {
    let fx = Fixture::new(2001).await;
    let list = fx.list().await;
    for position in 1..=2 {
        let title = task_title_text();
        let response = fx.add(&list, &title).await;
        assert_eq!(response.status(), 201);
        let location = response.headers()["location"].to_str().unwrap().to_owned();
        let task: Value = response.json().await.unwrap();
        assert_eq!(
            location,
            format!(
                "/api/v1/lists/{list}/tasks/{}/status",
                task["id"].as_str().unwrap()
            )
        );
        assert_eq!(task["listId"], list);
        assert_eq!(task["title"], title);
        assert_eq!(task["status"], "open");
        assert_eq!(task["version"], 1);
        assert_eq!(task["position"], position);
    }
}

#[tokio::test]
async fn us1_08_09_10_title_validation() {
    let fx = Fixture::new(2002).await;
    let list = fx.list().await;
    let blank = fx.add(&list, " ").await;
    assert_eq!(blank.status(), 422);
    assert_eq!(
        problem(blank).await["errors"],
        json!([{ "field": "title", "code": "required" }])
    );

    let too_long = fx
        .add(&list, &title_of_graphemes(TaskTitle::MAX_GRAPHEMES + 1))
        .await;
    assert_eq!(too_long.status(), 422);
    assert_eq!(
        problem(too_long).await["errors"],
        json!([{ "field": "title", "code": "too-long", "limit": TaskTitle::MAX_GRAPHEMES }])
    );

    // At the limit, with accents and emoji counted as one character each (US1-10).
    let at_limit = title_of_graphemes(TaskTitle::MAX_GRAPHEMES);
    assert_eq!(fx.add(&list, &at_limit).await.status(), 201);
}

#[tokio::test]
async fn us1_12_unknown_list_is_404() {
    let fx = Fixture::new(2003).await;
    let unknown = domain::ports::ListIdGenerator::next_list_id(fx.injected.ids.as_ref());
    let response = fx.add(&unknown.to_string(), &task_title_text()).await;
    assert_eq!(response.status(), 404);
    assert_eq!(
        problem(response).await["type"],
        problem_types::LIST_NOT_FOUND.uri
    );
}

#[tokio::test]
async fn us1_21_list_full_at_100_is_409() {
    let fx = Fixture::new(2004).await;
    let list = fx.list().await;
    for _ in 0..TaskList::MAX_TASKS {
        assert_eq!(fx.add(&list, &task_title_text()).await.status(), 201);
    }
    let response = fx.add(&list, &task_title_text()).await;
    assert_eq!(response.status(), 409);
    assert_eq!(
        problem(response).await["type"],
        problem_types::LIST_FULL.uri
    );
    let read: Value = client()
        .get(fx.server.url(&format!("/api/v1/lists/{list}")))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(read["tasks"].as_array().unwrap().len(), TaskList::MAX_TASKS);
}

#[tokio::test]
async fn us1_16_replay_returns_the_same_body_and_stores_once() {
    let fx = Fixture::new(2005).await;
    let list = fx.list().await;
    let idempotency_key = key(&fx.injected);
    let body = json!({ "title": task_title_text() });
    let path = format!("/api/v1/lists/{list}/tasks");
    let first: Value = fx
        .post(&path, &idempotency_key, &body)
        .await
        .json()
        .await
        .unwrap();
    let second = fx.post(&path, &idempotency_key, &body).await;
    assert_eq!(second.status(), 201);
    assert!(second.headers().contains_key("location"));
    assert_eq!(second.json::<Value>().await.unwrap(), first);
    let read: Value = client()
        .get(fx.server.url(&format!("/api/v1/lists/{list}")))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(read["tasks"].as_array().unwrap().len(), 1);
}
