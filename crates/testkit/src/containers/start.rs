//! Container start attempts. Rootless Docker can pick a host port that a host process already
//! holds; the start then fails with "address already in use" (research R12). A new attempt gets
//! a new port from Docker.

use testcontainers::TestcontainersError;
use testcontainers::bollard::errors::Error as BollardError;
use testcontainers::core::error::ClientError;

/// Most start attempts while Docker reports the host port it picked as in use.
pub(super) const START_ATTEMPTS: usize = 3;

/// The part of Docker's start error that names a host port in use.
const PORT_IN_USE: &str = "address already in use";

/// Runs `start` until it succeeds, fails with another error, or `START_ATTEMPTS` attempts
/// failed with a host port in use. Each retry is logged on stderr.
pub(super) async fn retry_on_port_conflict<T, F, Fut>(
    mut start: F,
) -> Result<T, TestcontainersError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, TestcontainersError>>,
{
    let mut attempt = 1;
    loop {
        match start().await {
            Err(error) if attempt < START_ATTEMPTS && host_port_in_use(&error) => {
                eprintln!(
                    "testkit: test container start attempt {attempt} of {START_ATTEMPTS}: \
                     {error}; starting again"
                );
                attempt += 1;
            }
            result => return result,
        }
    }
}

/// Whether Docker could not start the container because its host port is in use.
fn host_port_in_use(error: &TestcontainersError) -> bool {
    matches!(
        error,
        TestcontainersError::Client(ClientError::StartContainer(
            BollardError::DockerResponseServerError { message, .. }
        )) if message.contains(PORT_IN_USE)
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{
        BollardError, ClientError, START_ATTEMPTS, TestcontainersError, retry_on_port_conflict,
    };

    /// Docker's status for both errors below.
    const SERVER_ERROR: u16 = 500;

    fn start_error(message: &str) -> TestcontainersError {
        TestcontainersError::Client(ClientError::StartContainer(
            BollardError::DockerResponseServerError {
                status_code: SERVER_ERROR,
                message: message.to_owned(),
            },
        ))
    }

    /// The error of 2026-12-07 (Phase 6 runs), shortened.
    fn port_in_use() -> TestcontainersError {
        start_error(
            "failed to set up container networking: driver failed programming external \
             connectivity on endpoint tasklists-test-x-1: error while calling RootlessKit \
             PortManager.AddPort(): listen tcp4 0.0.0.0:34784: bind: address already in use",
        )
    }

    fn other_error() -> TestcontainersError {
        start_error("no such image")
    }

    /// Runs `retry_on_port_conflict` over `results`, one per attempt; returns whether it
    /// started and how many attempts it made.
    fn attempts(
        results: &[fn() -> TestcontainersError],
        starts_at: Option<usize>,
    ) -> (bool, usize) {
        let calls = Cell::new(0);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let started = runtime.block_on(retry_on_port_conflict(|| {
            let call = calls.get();
            calls.set(call + 1);
            let result = if Some(call) == starts_at {
                Ok(())
            } else {
                Err(results[call.min(results.len() - 1)]())
            };
            async move { result }
        }));
        (started.is_ok(), calls.get())
    }

    #[test]
    fn edge_host_port_in_use_starts_on_a_later_attempt() {
        let last = START_ATTEMPTS - 1;
        assert_eq!(attempts(&[port_in_use], Some(last)), (true, START_ATTEMPTS));
    }

    #[test]
    fn edge_host_port_in_use_stops_after_start_attempts() {
        assert_eq!(attempts(&[port_in_use], None), (false, START_ATTEMPTS));
    }

    #[test]
    fn edge_other_start_errors_are_not_retried() {
        let only_other: [fn() -> TestcontainersError; 1] = [other_error];
        assert_eq!(attempts(&only_other, None), (false, only_other.len()));
        let in_use_then_other: [fn() -> TestcontainersError; 2] = [port_in_use, other_error];
        assert_eq!(
            attempts(&in_use_then_other, None),
            (false, in_use_then_other.len())
        );
    }
}
