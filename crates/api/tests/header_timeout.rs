//! Slow or idle connections are closed: hyper has no header-read timeout unless the server sets
//! one, and `TimeoutLayer` only starts after the request head is parsed.

mod common;

use std::net::SocketAddr;
use std::time::Duration;

use common::{Injected, UNREACHABLE_DATABASE_URL, empty_static_dir, state, test_config};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// The header-read timeout under test.
const HEADER_TIMEOUT: Duration = Duration::from_millis(200);
/// Upper bound for "closed within the timeout": the timeout plus generous scheduling slack.
const CLOSE_DEADLINE: Duration = Duration::from_secs(5);

async fn start() -> (SocketAddr, tokio::sync::oneshot::Sender<()>) {
    let dir = empty_static_dir();
    let config = test_config(UNREACHABLE_DATABASE_URL, dir.path(), &[]);
    let router = api::app::router(state(config, &Injected::seeded(50)));
    let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
        .await
        .unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let _keep_dir = dir;
        api::server::serve_with_header_timeout(listener, router, HEADER_TIMEOUT, async {
            let _ = stopped.await;
        })
        .await
        .unwrap();
    });
    (address, stop)
}

#[tokio::test]
async fn a_partial_request_head_is_closed_within_the_timeout() {
    let (address, _stop) = start().await;
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream
        .write_all(b"GET /health/live HTTP/1.1\r\nHost: x\r\n")
        .await
        .unwrap();

    let mut received = Vec::new();
    let closed = tokio::time::timeout(CLOSE_DEADLINE, stream.read_to_end(&mut received)).await;
    assert!(
        closed.is_ok(),
        "connection still open after {CLOSE_DEADLINE:?}"
    );
}

#[tokio::test]
async fn an_idle_keep_alive_connection_is_closed() {
    let (address, _stop) = start().await;
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream
        .write_all(b"GET /health/live HTTP/1.1\r\nHost: x\r\n\r\n")
        .await
        .unwrap();
    let mut buffer = [0_u8; 4096];
    let read = stream.read(&mut buffer).await.unwrap();
    assert!(buffer[..read].starts_with(b"HTTP/1.1 200"));

    let mut rest = Vec::new();
    let closed = tokio::time::timeout(CLOSE_DEADLINE, stream.read_to_end(&mut rest)).await;
    assert!(
        closed.is_ok(),
        "idle connection still open after {CLOSE_DEADLINE:?}"
    );
}
