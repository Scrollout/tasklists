//! Process lifecycle: start (config → database → migrations → listener) and graceful
//! shutdown on `SIGTERM` within `SHUTDOWN_GRACE_SECONDS` (Principle VIII).

use std::future::Future;
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use axum::http::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use repository::Database;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tower::ServiceExt;

use crate::app::{AppState, metrics_router, router};
use crate::config::Config;
use crate::telemetry;

/// Why the server stopped with an error.
#[derive(Debug, Error)]
pub enum RunError {
    #[error(
        "DATABASE_URL: invalid database URL; \
         percent-encode special characters in the user and password"
    )]
    DatabaseUrl(#[from] repository::InvalidDatabaseUrl),
    #[error(transparent)]
    Migration(#[from] repository::MigrationFailed),
    #[error("cannot listen: {0}")]
    Io(#[from] io::Error),
}

/// Wait after a failed `accept` (e.g. out of file descriptors) before trying again.
const ACCEPT_ERROR_BACKOFF: Duration = Duration::from_secs(1);

/// Serves `router` on `listener` until `shutdown` completes, then drains open requests.
/// Uses the default header-read timeout; see [`serve_with_header_timeout`].
///
/// # Errors
///
/// I/O errors from the listener.
pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let timeout = Duration::from_millis(Config::DEFAULT_HEADER_READ_TIMEOUT_MS);
    serve_with_header_timeout(listener, router, timeout, shutdown).await
}

/// Like [`serve`], with a limit on how long a client may take to send a request head. The limit
/// covers a new connection and the wait between requests on a kept-alive connection, so partial
/// and idle connections are closed. `TimeoutLayer` cannot do this: it starts after the head is
/// parsed.
///
/// # Errors
///
/// Never today; the signature keeps room for listener errors.
pub async fn serve_with_header_timeout(
    listener: TcpListener,
    router: Router,
    header_read_timeout: Duration,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let graceful = GracefulShutdown::new();
    let mut shutdown = std::pin::pin!(shutdown);
    loop {
        let (stream, peer) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(connection) => connection,
                Err(error) => {
                    tracing::warn!(%error, "accept failed");
                    tokio::time::sleep(ACCEPT_ERROR_BACKOFF).await;
                    continue;
                }
            },
            () = &mut shutdown => break,
        };
        let router = router.clone();
        let service = service_fn(move |mut request: Request<Incoming>| {
            request.extensions_mut().insert(ConnectInfo(peer));
            router.clone().oneshot(request)
        });
        let mut http = http1::Builder::new();
        http.timer(TokioTimer::new())
            .header_read_timeout(header_read_timeout);
        let connection = graceful.watch(http.serve_connection(TokioIo::new(stream), service));
        tokio::spawn(async move {
            if let Err(error) = connection.await {
                tracing::debug!(%error, "connection closed with an error");
            }
        });
    }
    graceful.shutdown().await;
    Ok(())
}

/// Runs the API until `SIGTERM` or `SIGINT`.
///
/// # Errors
///
/// [`RunError`] if the database URL is invalid, migrations fail, or the address is taken.
pub async fn run(config: Config) -> Result<(), RunError> {
    telemetry::init_logging(&config.log_level);
    let _ = telemetry::metrics_handle();
    telemetry::spawn_upkeep();
    let db = Database::connect(&config.db_settings())?;
    db.migrate().await?;
    let state = AppState::new(config.clone(), db.clone());
    let sweep = config.sweep_settings();
    let (sweep_db, sweep_clock) = (db.clone(), state.clock.clone());
    tokio::spawn(repository::sweeper::run(sweep.interval, move || {
        let (db, clock) = (sweep_db.clone(), sweep_clock.clone());
        async move {
            // A failed sweep leaves keys for the next tick; nothing else depends on it.
            // `sweep_batch` already logged the cause.
            let _ = repository::sweeper::sweep_expired(
                &db,
                clock.as_ref(),
                sweep.ttl,
                sweep.batch_size,
            )
            .await;
        }
    }));

    let listener = TcpListener::bind(config.listen_addr).await?;
    tracing::info!(address = %config.listen_addr, "listening");
    let metrics_listener = TcpListener::bind(config.metrics_addr).await?;
    tracing::info!(address = %config.metrics_addr, "serving metrics");

    let (signalled, mut on_signal) = watch::channel(false);
    let shutdown = async move {
        wait_for_signal().await;
        tracing::info!("shutting down");
        let _ = signalled.send(true);
    };
    let mut metrics_stop = on_signal.clone();
    tokio::spawn(async move {
        let stopped = serve(metrics_listener, metrics_router(), async move {
            let _ = metrics_stop.wait_for(|signalled| *signalled).await;
        })
        .await;
        if let Err(error) = stopped {
            tracing::error!(%error, "metrics listener failed");
        }
    });
    let header_read_timeout = config.header_read_timeout;
    let grace = config.shutdown_grace;
    let deadline = async move {
        let _ = on_signal.wait_for(|signalled| *signalled).await;
        tokio::time::sleep(grace).await;
    };
    tokio::select! {
        result = serve_with_header_timeout(
            listener, router(state), header_read_timeout, shutdown,
        ) => result?,
        () = deadline => tracing::warn!("grace period over; exiting with requests still open"),
    }
    tracing::info!("stopped");
    Ok(())
}

async fn wait_for_signal() {
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        () = terminate => {},
    }
}

/// Longest wait for the health check answer.
const HEALTHCHECK_TIMEOUT: Duration = Duration::from_secs(3);

/// `tasklists healthcheck`: requests `/health/ready` on the local listener. The runtime image
/// has no shell or curl, so the compose health check calls the binary (research R13).
pub async fn healthcheck(config: &Config) -> bool {
    let mut address = config.listen_addr;
    if address.ip().is_unspecified() {
        address.set_ip(IpAddr::V4(Ipv4Addr::LOCALHOST));
    }
    let check = async {
        let mut stream = TcpStream::connect(address).await.ok()?;
        let request = "GET /health/ready HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
        stream.write_all(request.as_bytes()).await.ok()?;
        let mut response = String::new();
        stream.read_to_string(&mut response).await.ok()?;
        Some(response.starts_with("HTTP/1.1 200"))
    };
    matches!(
        tokio::time::timeout(HEALTHCHECK_TIMEOUT, check).await,
        Ok(Some(true))
    )
}
