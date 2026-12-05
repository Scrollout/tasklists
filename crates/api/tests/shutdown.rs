//! Graceful shutdown (constitution Principle VIII): on `SIGTERM`, an in-flight request completes
//! and the process exits within `SHUTDOWN_GRACE_SECONDS`.

mod common;

use std::process::Stdio;
use std::time::Duration;

use common::{config_from, start_postgres};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;

/// Log message the server writes once it accepts connections.
const LISTENING_MESSAGE: &str = "listening";
/// Log message `tower_http`'s trace layer writes (at `debug`) once a request's head is read.
const REQUEST_STARTED_MESSAGE: &str = "started processing request";
/// Log filter that adds the trace layer's request events to the default level.
const LOG_FILTER: &str = "info,tower_http=debug";
/// Upper bound for the server to start.
const START_TIMEOUT: Duration = Duration::from_secs(60);

#[tokio::test]
async fn sigterm_drains_in_flight_requests_then_exits() {
    let postgres = start_postgres().await;
    let dir = tempfile::tempdir().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let listen = format!("127.0.0.1:{port}");
    let grace = config_from(&[("DATABASE_URL", &postgres.url)]).shutdown_grace;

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

    // Wait for the "listening" log line: event driven, no sleeps.
    let mut logs = BufReader::new(child.stdout.take().unwrap()).lines();
    tokio::time::timeout(START_TIMEOUT, async {
        while let Some(line) = logs.next_line().await.unwrap() {
            if line.contains(LISTENING_MESSAGE) {
                return;
            }
        }
        panic!("server exited before listening");
    })
    .await
    .expect("server did not start");
    // Keep draining logs; report when the server has started the in-flight request.
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let mut started_tx = Some(started_tx);
        while let Ok(Some(line)) = logs.next_line().await {
            if line.contains(REQUEST_STARTED_MESSAGE)
                && let Some(tx) = started_tx.take()
            {
                let _ = tx.send(());
            }
        }
    });

    // Start a request and send only half of its body.
    let body = format!("{{\"title\":\"{}\"}}", testkit::list_title_text());
    let (first, rest) = body.split_at(body.len() / 2);
    let key = testkit::SequentialIds::with_default_seed().next_key();
    let mut stream = TcpStream::connect(&listen).await.unwrap();
    let head = format!(
        "POST /api/v1/lists HTTP/1.1\r\nHost: {listen}\r\nContent-Type: application/json\r\n\
         Idempotency-Key: {key}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(first.as_bytes()).await.unwrap();
    stream.flush().await.unwrap();
    // Signal only once the server is handling the request; an idle connection would be closed.
    tokio::time::timeout(START_TIMEOUT, started_rx)
        .await
        .expect("server did not start the request")
        .unwrap();

    let pid = child.id().unwrap().to_string();
    let killed = Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .await
        .unwrap();
    assert!(killed.success());

    // The in-flight request still completes.
    stream.write_all(rest.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    assert!(response.starts_with("HTTP/1.1 201"), "got: {response}");

    // The process exits cleanly within the grace period.
    let status = tokio::time::timeout(grace, child.wait())
        .await
        .expect("exits within the grace period")
        .unwrap();
    assert!(status.success(), "exit status {status}");
}
