//! Request logs never contain a list ID: list addresses act as access secrets (FR-022), so the
//! request span carries the matched route template, not the request path.

mod common;

use std::process::Stdio;
use std::time::Duration;

use common::{Injected, key, start_postgres};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

/// Log message the server writes once it accepts connections.
const LISTENING_MESSAGE: &str = "listening";
/// Log message `tower_http`'s trace layer writes (at `debug`) when a response is sent.
const FINISHED_MESSAGE: &str = "finished processing request";
/// Log filter that adds the trace layer's request events to the default level.
const LOG_FILTER: &str = "info,tower_http=debug";
/// Route template the span records for a list read.
const LIST_ROUTE: &str = "/api/v1/lists/{listId}";
/// Upper bound for the server to start or to log a request.
const WAIT: Duration = Duration::from_secs(60);

#[tokio::test]
async fn request_logs_never_contain_a_list_id() {
    let postgres = start_postgres().await;
    let dir = tempfile::tempdir().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let listen = format!("127.0.0.1:{port}");
    let mut child = Command::new(assert_cmd::cargo::cargo_bin!("tasklists"))
        .env_clear()
        .envs(common::coverage_env())
        .env("DATABASE_URL", &postgres.url)
        .env("LISTEN_ADDR", &listen)
        .env("METRICS_ADDR", "127.0.0.1:0")
        .env("STATIC_DIR", dir.path())
        .env("LOG_LEVEL", LOG_FILTER)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .unwrap();

    let (lines_tx, mut lines_rx) = mpsc::unbounded_channel::<String>();
    let mut logs = BufReader::new(child.stdout.take().unwrap()).lines();
    tokio::spawn(async move {
        while let Ok(Some(line)) = logs.next_line().await {
            if lines_tx.send(line).is_err() {
                return;
            }
        }
    });
    let mut lines = Vec::new();
    let mut wait_for = async |message: &str, count: usize| {
        tokio::time::timeout(WAIT, async {
            while lines
                .iter()
                .filter(|l: &&String| l.contains(message))
                .count()
                < count
            {
                lines.push(lines_rx.recv().await.expect("server exited"));
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no {count}× {message:?} in logs"));
    };
    wait_for(LISTENING_MESSAGE, 1).await;

    let base = format!("http://{listen}");
    let http = reqwest::Client::new();
    let injected = Injected::seeded(4001);
    let created: Value = http
        .post(format!("{base}/api/v1/lists"))
        .header("idempotency-key", key(&injected))
        .json(&json!({ "title": testkit::list_title_text() }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = created["id"].as_str().unwrap().to_owned();
    // The API read, the UI page for the list, an add-task write, and two status changes:
    // one stored (`200`) and one from a stale version (`412`).
    let api_read = http.get(format!("{base}/api/v1/lists/{id}")).send().await;
    assert_eq!(api_read.unwrap().status(), 200);
    http.get(format!("{base}/lists/{id}")).send().await.unwrap();
    let task: Value = http
        .post(format!("{base}/api/v1/lists/{id}/tasks"))
        .header("idempotency-key", key(&injected))
        .json(&json!({ "title": testkit::task_title_text() }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let status_url = format!(
        "{base}/api/v1/lists/{id}/tasks/{}/status",
        task["id"].as_str().unwrap()
    );
    let if_match = format!("\"{}\"", task["version"]);
    for expected in [200, 412] {
        let response = http
            .put(&status_url)
            .header("idempotency-key", key(&injected))
            .header("if-match", &if_match)
            .json(&json!({ "status": "done" }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
    wait_for(FINISHED_MESSAGE, 6).await;

    let leaked: Vec<&String> = lines.iter().filter(|line| line.contains(&id)).collect();
    assert!(leaked.is_empty(), "list ID in logs: {leaked:#?}");
    assert!(
        lines.iter().any(|line| line.contains(LIST_ROUTE)),
        "the span records the route template"
    );
    stop(&mut child).await;
}

/// Stops the server with SIGTERM, not the SIGKILL of `kill_on_drop`: a killed process writes
/// no coverage data.
async fn stop(child: &mut tokio::process::Child) {
    let pid = child.id().unwrap().to_string();
    let signalled = Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .await
        .unwrap();
    assert!(signalled.success());
    let status = tokio::time::timeout(WAIT, child.wait())
        .await
        .expect("server stops after SIGTERM")
        .unwrap();
    assert!(status.success(), "exit status {status}");
}
