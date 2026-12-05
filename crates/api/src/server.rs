//! Process lifecycle: start (config → database → migrations → listener) and graceful
//! shutdown on `SIGTERM` within `SHUTDOWN_GRACE_SECONDS` (Principle VIII).

use std::future::Future;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use axum::Router;
use repository::Database;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use crate::app::{AppState, router};
use crate::config::Config;
use crate::telemetry;

/// Why the server stopped with an error.
#[derive(Debug, Error)]
pub enum RunError {
    #[error("invalid database URL")]
    DatabaseUrl(#[from] repository::InvalidDatabaseUrl),
    #[error(transparent)]
    Migration(#[from] repository::MigrationFailed),
    #[error("cannot listen: {0}")]
    Io(#[from] io::Error),
}

/// Serves `router` on `listener` until `shutdown` completes, then drains open requests.
///
/// # Errors
///
/// I/O errors from the listener.
pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown)
    .await
}

/// Runs the API until `SIGTERM` or `SIGINT`.
///
/// # Errors
///
/// [`RunError`] if the database URL is invalid, migrations fail, or the address is taken.
pub async fn run(config: Config) -> Result<(), RunError> {
    telemetry::init_logging(&config.log_level);
    let _ = telemetry::metrics_handle();
    let db = Database::connect(&config.db_settings())?;
    db.migrate().await?;
    let state = AppState::new(config.clone(), db.clone());
    tokio::spawn(repository::sweeper::run(
        db.clone(),
        state.clock.clone(),
        config.sweep_settings(),
    ));

    let listener = TcpListener::bind(config.listen_addr).await?;
    tracing::info!(address = %config.listen_addr, "listening");

    let (signalled, mut on_signal) = watch::channel(false);
    let shutdown = async move {
        wait_for_signal().await;
        tracing::info!("shutting down");
        let _ = signalled.send(true);
    };
    let grace = config.shutdown_grace;
    let deadline = async move {
        let _ = on_signal.wait_for(|signalled| *signalled).await;
        tokio::time::sleep(grace).await;
    };
    tokio::select! {
        result = serve(listener, router(state), shutdown) => result?,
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
