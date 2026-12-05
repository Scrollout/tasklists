//! Rate limit (FR-024, SC-008; research R5). Driven by an injected clock: no sleeps.

mod common;

use std::sync::Arc;
use std::time::Duration as StdDuration;

use api::problem_types;
use api::rate_limit::{Decision, RateLimitSettings, RateLimiter};
use common::{
    Injected, TestServer, client, config_from, empty_static_dir, key, problem, shared_database_url,
    state, test_config,
};
use serde_json::{Value, json};
use testkit::{FixedClock, a_blank_title, list_title_text, task_title_text};
use time::Duration;

const URL: &str = "postgres://localhost/tasklists";
/// Writes attempted in SC-008.
const SC008_WRITES: usize = 100;
/// FR-024: 30 changes in any 60-second window.
const FR024_MAX_CHANGES: usize = 30;
const FR024_WINDOW: StdDuration = StdDuration::from_secs(60);

fn settings() -> RateLimitSettings {
    let config = config_from(&[("DATABASE_URL", URL)]);
    config.rate_limit_settings()
}

fn window() -> Duration {
    Duration::try_from(settings().window).unwrap()
}

fn limiter(clock: &Arc<FixedClock>) -> RateLimiter {
    RateLimiter::new(settings(), clock.clone())
}

#[test]
fn defaults_equal_fr_024() {
    let config = config_from(&[("DATABASE_URL", URL)]);
    assert_eq!(config.rate_limit_max_changes, FR024_MAX_CHANGES);
    assert_eq!(config.rate_limit_window, FR024_WINDOW);
}

#[test]
fn writes_up_to_the_limit_are_accepted_then_rejected() {
    let clock = Arc::new(FixedClock::new());
    let limiter = limiter(&clock);
    for _ in 0..settings().max_changes {
        assert_eq!(limiter.check("a"), Decision::Allowed);
    }
    assert!(matches!(limiter.check("a"), Decision::Limited { .. }));
    // Another client has its own budget.
    assert_eq!(limiter.check("b"), Decision::Allowed);
}

#[test]
fn sc008_100_writes_in_one_window_accept_exactly_the_limit() {
    let clock = Arc::new(FixedClock::new());
    let limiter = limiter(&clock);
    let step = window() / i32::try_from(SC008_WRITES).unwrap();
    let mut accepted = 0;
    for _ in 0..SC008_WRITES {
        if limiter.check("a") == Decision::Allowed {
            accepted += 1;
        }
        clock.advance(step / 2);
    }
    assert_eq!(accepted, settings().max_changes);
}

#[test]
fn retry_after_is_oldest_plus_window_minus_now_rounded_up() {
    let clock = Arc::new(FixedClock::new());
    let limiter = limiter(&clock);
    let first_gap = Duration::milliseconds(1500);
    assert_eq!(limiter.check("a"), Decision::Allowed);
    clock.advance(first_gap);
    for _ in 1..settings().max_changes {
        assert_eq!(limiter.check("a"), Decision::Allowed);
    }
    // oldest + window − now = window − 1.5 s → rounded up.
    let remaining = window() - first_gap;
    let expected = u64::try_from(remaining.whole_seconds()).unwrap()
        + u64::from(remaining.subsec_nanoseconds() > 0);
    assert_eq!(
        limiter.check("a"),
        Decision::Limited {
            retry_after_seconds: expected
        }
    );
}

#[test]
fn us1_23_after_waiting_retry_after_the_next_write_is_accepted() {
    let clock = Arc::new(FixedClock::new());
    let limiter = limiter(&clock);
    for _ in 0..settings().max_changes {
        limiter.check("a");
    }
    let Decision::Limited {
        retry_after_seconds,
    } = limiter.check("a")
    else {
        panic!("expected a rejection");
    };
    clock.advance(Duration::seconds(
        i64::try_from(retry_after_seconds).unwrap(),
    ));
    assert_eq!(limiter.check("a"), Decision::Allowed);
}

#[test]
fn the_window_slides() {
    let clock = Arc::new(FixedClock::new());
    let limiter = limiter(&clock);
    let half = window() / 2;
    let max = settings().max_changes;
    for _ in 0..max / 2 {
        limiter.check("a");
    }
    clock.advance(half);
    for _ in max / 2..max {
        limiter.check("a");
    }
    assert!(matches!(limiter.check("a"), Decision::Limited { .. }));
    // The first half leaves the window; the second half still counts.
    clock.advance(half);
    for _ in 0..max / 2 {
        assert_eq!(limiter.check("a"), Decision::Allowed);
    }
    assert!(matches!(limiter.check("a"), Decision::Limited { .. }));
}

#[test]
fn client_table_is_capped_with_sweep_and_lru_eviction() {
    let clock = Arc::new(FixedClock::new());
    let max_clients = 3;
    let limiter = RateLimiter::new(
        RateLimitSettings {
            max_clients,
            ..settings()
        },
        clock.clone(),
    );
    for client in ["a", "b", "c"] {
        limiter.check(client);
        clock.advance(Duration::SECOND);
    }
    // Table full: the least recently active client ("a") is evicted for "d".
    limiter.check("d");
    assert_eq!(limiter.client_count(), max_clients);
    assert!(!limiter.tracks("a"));
    assert!(limiter.tracks("d"));
    // After a quiet window, the sweep drops every idle client.
    clock.advance(window());
    limiter.check("e");
    assert_eq!(limiter.client_count(), 1);
}

#[tokio::test]
async fn sc008_over_http_exactly_the_limit_is_stored() {
    let url = shared_database_url().await;
    let dir = empty_static_dir();
    let injected = Injected::seeded(3001);
    let config = test_config(
        &url,
        dir.path(),
        &[("RATE_LIMIT_CLIENT_IP_HEADER", "X-Forwarded-For")],
    );
    let max = config.rate_limit_max_changes;
    let server = TestServer::start(state(config, &injected)).await;
    let http = client();

    let list: Value = http
        .post(server.url("/api/v1/lists"))
        .header("x-forwarded-for", "10.0.0.1")
        .header("idempotency-key", key(&injected))
        .json(&json!({ "title": list_title_text() }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let list_id = list["id"].as_str().unwrap();

    let mut limited = 0;
    for _ in 0..SC008_WRITES {
        let response = http
            .post(server.url(&format!("/api/v1/lists/{list_id}/tasks")))
            .header("x-forwarded-for", "10.0.0.2")
            .header("idempotency-key", key(&injected))
            .json(&json!({ "title": task_title_text() }))
            .send()
            .await
            .unwrap();
        if response.status() == 429 {
            assert!(response.headers().contains_key("retry-after"));
            let body = problem(response).await;
            assert_eq!(body["type"], problem_types::RATE_LIMITED.uri);
            assert!(body["retryAfterSeconds"].as_u64().unwrap() >= 1);
            limited += 1;
        } else {
            assert_eq!(response.status(), 201);
        }
    }
    assert_eq!(limited, SC008_WRITES - max);

    // Reads are never limited; stored tasks are counted through the API, not SQL.
    let read: Value = http
        .get(server.url(&format!("/api/v1/lists/{list_id}")))
        .header("x-forwarded-for", "10.0.0.2")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(read["tasks"].as_array().unwrap().len(), max);

    // US1-23 second half: after waiting Retry-After, the next write is accepted.
    injected.clock.advance(window());
    let response = http
        .post(server.url(&format!("/api/v1/lists/{list_id}/tasks")))
        .header("x-forwarded-for", "10.0.0.2")
        .header("idempotency-key", key(&injected))
        .json(&json!({ "title": task_title_text() }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 201);
}

#[tokio::test]
async fn client_ip_header_is_ignored_unless_configured() {
    let dir = empty_static_dir();
    let injected = Injected::seeded(3002);
    let config = test_config(common::UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let max = config.rate_limit_max_changes;
    let server = TestServer::start(state(config, &injected)).await;
    let http = client();
    // Blank titles are rejected before storage, so no database is needed; every write counts.
    let mut statuses = Vec::new();
    for n in 0..=max {
        let response = http
            .post(server.url("/api/v1/lists"))
            .header("x-forwarded-for", format!("10.1.0.{n}"))
            .header("idempotency-key", key(&injected))
            .json(&json!({ "title": a_blank_title() }))
            .send()
            .await
            .unwrap();
        statuses.push(response.status().as_u16());
    }
    assert!(statuses[..max].iter().all(|s| *s == 422));
    assert_eq!(statuses[max], 429);
}

/// Sends `max + 1` blank-title writes (rejected before storage, but counted), each with the
/// `X-Forwarded-For` value `forwarded(n)`, and returns the statuses.
async fn statuses_with_forwarded_for(seed: u64, forwarded: impl Fn(usize) -> String) -> Vec<u16> {
    let dir = empty_static_dir();
    let injected = Injected::seeded(seed);
    let config = test_config(
        common::UNREACHABLE_DATABASE_URL,
        dir.path(),
        &[("RATE_LIMIT_CLIENT_IP_HEADER", "X-Forwarded-For")],
    );
    let max = config.rate_limit_max_changes;
    let server = TestServer::start(state(config, &injected)).await;
    let http = client();
    let mut statuses = Vec::new();
    for n in 0..=max {
        let response = http
            .post(server.url("/api/v1/lists"))
            .header("x-forwarded-for", forwarded(n))
            .header("idempotency-key", key(&injected))
            .json(&json!({ "title": a_blank_title() }))
            .send()
            .await
            .unwrap();
        statuses.push(response.status().as_u16());
    }
    statuses
}

fn only_the_last_is_limited(statuses: &[u16]) -> bool {
    let (last, rest) = statuses.split_last().unwrap();
    rest.iter().all(|s| *s == 422) && *last == 429
}

#[tokio::test]
async fn client_ip_header_uses_the_address_the_proxy_appended() {
    // The client controls everything left of the proxy's own entry; varying it gives no
    // fresh bucket.
    let statuses = statuses_with_forwarded_for(3003, |n| format!("203.0.113.{n}, 10.3.0.1")).await;
    assert!(only_the_last_is_limited(&statuses), "{statuses:?}");
}

#[tokio::test]
async fn client_ip_header_that_is_not_an_address_falls_back_to_the_peer() {
    let statuses = statuses_with_forwarded_for(3004, |n| format!("client-{n}")).await;
    assert!(only_the_last_is_limited(&statuses), "{statuses:?}");
}

#[tokio::test]
async fn client_ip_header_uses_the_last_header_line() {
    // A proxy that appends its own `X-Forwarded-For` line leaves the client's line first; the
    // client varying its line gets no fresh bucket.
    let dir = empty_static_dir();
    let injected = Injected::seeded(3005);
    let config = test_config(
        common::UNREACHABLE_DATABASE_URL,
        dir.path(),
        &[("RATE_LIMIT_CLIENT_IP_HEADER", "X-Forwarded-For")],
    );
    let max = config.rate_limit_max_changes;
    let server = TestServer::start(state(config, &injected)).await;
    let http = client();
    let mut statuses = Vec::new();
    for n in 0..=max {
        let response = http
            .post(server.url("/api/v1/lists"))
            .header("x-forwarded-for", format!("203.0.113.{n}"))
            .header("x-forwarded-for", "10.3.0.1")
            .header("idempotency-key", key(&injected))
            .json(&json!({ "title": a_blank_title() }))
            .send()
            .await
            .unwrap();
        statuses.push(response.status().as_u16());
    }
    assert!(only_the_last_is_limited(&statuses), "{statuses:?}");
}
