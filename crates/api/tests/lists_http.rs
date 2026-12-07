//! HTTP: create and read lists (FR-001 to FR-004, FR-009 to FR-015, FR-022; research R7, R8).

mod common;

use api::problem_types;
use common::{
    Injected, TestServer, client, empty_static_dir, key, problem, shared_database_url,
    start_migrated_postgres, state, test_config,
};
use domain::ListTitle;
use serde_json::{Value, json};
use testkit::{
    a_blank_title, a_malformed_id, a_title_with_nul, list_title_text, title_of_graphemes,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

async fn server(seed: u64) -> (TestServer, Injected, tempfile::TempDir) {
    let url = shared_database_url().await;
    let dir = empty_static_dir();
    let injected = Injected::seeded(seed);
    let server = TestServer::start(state(test_config(&url, dir.path(), &[]), &injected)).await;
    (server, injected, dir)
}

async fn create(server: &TestServer, idempotency_key: &str, body: &Value) -> reqwest::Response {
    client()
        .post(server.url("/api/v1/lists"))
        .header("idempotency-key", idempotency_key)
        .json(body)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn us1_01_create_returns_201_with_location_and_no_tasks() {
    let (server, injected, _dir) = server(1001).await;
    let title = list_title_text();
    let response = create(&server, &key(&injected), &json!({ "title": title })).await;
    assert_eq!(response.status(), 201);
    let location = response.headers()["location"].to_str().unwrap().to_owned();
    let body: Value = response.json().await.unwrap();
    assert_eq!(
        location,
        format!("/api/v1/lists/{}", body["id"].as_str().unwrap())
    );
    assert_eq!(body["title"], title);
    assert_eq!(body["tasks"], json!([]));
    assert!(body["createdAt"].is_string());
}

/// US3.1, FR-008: any RFC 3339 rendering of the injected instant passes.
#[tokio::test]
async fn us3_01_created_at_is_the_injected_instant() {
    let (server, injected, _dir) = server(1031).await;
    let response = create(
        &server,
        &key(&injected),
        &json!({ "title": list_title_text() }),
    )
    .await;
    assert_eq!(response.status(), 201);
    let body: Value = response.json().await.unwrap();
    let text = body["createdAt"].as_str().unwrap();
    let created_at = OffsetDateTime::parse(text, &Rfc3339)
        .unwrap_or_else(|error| panic!("createdAt {text:?} is not RFC 3339: {error}"));
    assert_eq!(created_at, injected.now().as_offset_date_time());
}

#[tokio::test]
async fn us1_02_title_is_trimmed() {
    let (server, injected, _dir) = server(1002).await;
    let title = list_title_text();
    let response = create(
        &server,
        &key(&injected),
        &json!({ "title": format!("  {title}  ") }),
    )
    .await;
    assert_eq!(response.json::<Value>().await.unwrap()["title"], title);
}

#[tokio::test]
async fn us1_03_04_title_validation() {
    let (server, injected, _dir) = server(1003).await;
    let blank = create(
        &server,
        &key(&injected),
        &json!({ "title": a_blank_title() }),
    )
    .await;
    assert_eq!(blank.status(), 422);
    let body = problem(blank).await;
    assert_eq!(body["type"], problem_types::VALIDATION_FAILED.uri);
    assert_eq!(
        body["errors"],
        json!([{ "field": "title", "code": "required" }])
    );

    let long = title_of_graphemes(ListTitle::MAX_GRAPHEMES + 1);
    let too_long = create(&server, &key(&injected), &json!({ "title": long })).await;
    assert_eq!(too_long.status(), 422);
    let body = problem(too_long).await;
    assert_eq!(
        body["errors"],
        json!([{ "field": "title", "code": "too-long", "limit": ListTitle::MAX_GRAPHEMES }])
    );

    let at_limit = title_of_graphemes(ListTitle::MAX_GRAPHEMES);
    assert_eq!(
        create(&server, &key(&injected), &json!({ "title": at_limit }))
            .await
            .status(),
        201
    );
}

#[tokio::test]
async fn us1_24_title_with_nul_is_rejected() {
    let (server, injected, _dir) = server(1024).await;
    let nul = create(
        &server,
        &key(&injected),
        &json!({ "title": a_title_with_nul() }),
    )
    .await;
    assert_eq!(nul.status(), 422);
    let body = problem(nul).await;
    assert_eq!(
        body["errors"],
        json!([{ "field": "title", "code": "invalid-character" }])
    );
    assert_eq!(body["type"], problem_types::VALIDATION_FAILED.uri);
}

#[tokio::test]
async fn bad_requests_are_400() {
    let (server, injected, _dir) = server(1004).await;
    let missing_key = client()
        .post(server.url("/api/v1/lists"))
        .json(&json!({ "title": list_title_text() }))
        .send()
        .await
        .unwrap();
    assert_eq!(missing_key.status(), 400);
    assert_eq!(
        problem(missing_key).await["type"],
        problem_types::IDEMPOTENCY_KEY_MISSING.uri
    );

    let bad_key = create(
        &server,
        &a_malformed_id(),
        &json!({ "title": list_title_text() }),
    )
    .await;
    assert_eq!(bad_key.status(), 400);
    assert_eq!(
        problem(bad_key).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );

    let unknown_field = create(
        &server,
        &key(&injected),
        &json!({ "title": list_title_text(), "color": "red" }),
    )
    .await;
    assert_eq!(unknown_field.status(), 400);
    assert_eq!(
        problem(unknown_field).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );

    let bad_json = client()
        .post(server.url("/api/v1/lists"))
        .header("idempotency-key", key(&injected))
        .header("content-type", "application/json")
        .body("{")
        .send()
        .await
        .unwrap();
    assert_eq!(bad_json.status(), 400);
    assert_eq!(
        problem(bad_json).await["type"],
        problem_types::MALFORMED_REQUEST.uri
    );
}

#[tokio::test]
async fn us1_17_replay_returns_the_same_body() {
    let (server, injected, _dir) = server(1005).await;
    let idempotency_key = key(&injected);
    let body = json!({ "title": list_title_text() });
    let first = create(&server, &idempotency_key, &body).await;
    let first_location = first.headers()["location"].clone();
    let first: Value = first.json().await.unwrap();
    let second = create(&server, &idempotency_key, &body).await;
    assert_eq!(second.status(), 201);
    assert_eq!(second.headers()["location"], first_location);
    assert_eq!(second.json::<Value>().await.unwrap(), first);

    let reused = create(
        &server,
        &idempotency_key,
        &json!({ "title": list_title_text() }),
    )
    .await;
    assert_eq!(reused.status(), 422);
    assert_eq!(
        problem(reused).await["type"],
        problem_types::IDEMPOTENCY_KEY_REUSED.uri
    );
}

#[tokio::test]
async fn us1_06_get_returns_the_list_with_a_strong_etag() {
    let (server, injected, _dir) = server(1006).await;
    let created: Value = create(
        &server,
        &key(&injected),
        &json!({ "title": list_title_text() }),
    )
    .await
    .json()
    .await
    .unwrap();
    let response = client()
        .get(server.url(&format!(
            "/api/v1/lists/{}",
            created["id"].as_str().unwrap()
        )))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let etag = response.headers()["etag"].to_str().unwrap().to_owned();
    assert!(
        etag.starts_with('"') && etag.ends_with('"'),
        "strong ETag: {etag}"
    );
    assert_eq!(response.json::<Value>().await.unwrap(), created);
}

#[tokio::test]
async fn us1_12_20_unknown_or_malformed_id() {
    let (server, injected, _dir) = server(1007).await;
    let unknown = domain::ports::ListIdGenerator::next_list_id(injected.ids.as_ref());
    let response = client()
        .get(server.url(&format!("/api/v1/lists/{unknown}")))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
    assert_eq!(
        problem(response).await["type"],
        problem_types::LIST_NOT_FOUND.uri
    );

    let response = client()
        .get(server.url(&format!("/api/v1/lists/{}", a_malformed_id())))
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
async fn us1_14_15_database_stopped_is_503_with_retry_after() {
    let postgres = start_migrated_postgres().await;
    let dir = empty_static_dir();
    let injected = Injected::seeded(1008);
    let server = TestServer::start(state(
        test_config(&postgres.url, dir.path(), &[]),
        &injected,
    ))
    .await;
    let created: Value = create(
        &server,
        &key(&injected),
        &json!({ "title": list_title_text() }),
    )
    .await
    .json()
    .await
    .unwrap();
    postgres.container.stop().await.unwrap();

    let write = create(
        &server,
        &key(&injected),
        &json!({ "title": list_title_text() }),
    )
    .await;
    assert_eq!(write.status(), 503);
    assert!(write.headers().contains_key("retry-after"));
    assert_eq!(
        problem(write).await["type"],
        problem_types::STORAGE_UNAVAILABLE.uri
    );

    let read = client()
        .get(server.url(&format!(
            "/api/v1/lists/{}",
            created["id"].as_str().unwrap()
        )))
        .send()
        .await
        .unwrap();
    assert_eq!(read.status(), 503);
    assert!(read.headers().contains_key("retry-after"));
    assert_eq!(
        problem(read).await["type"],
        problem_types::STORAGE_UNAVAILABLE.uri
    );
}
