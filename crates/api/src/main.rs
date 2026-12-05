//! `tasklists`: the Tasklists API server.
//!
//! - `tasklists` or `tasklists serve`: run the API.
//! - `tasklists healthcheck`: exit 0 if the local API is ready (container health check).
//!
//! Exit codes: 0 success, 1 runtime failure, 2 configuration or usage error.
#![forbid(unsafe_code)]

use std::process::ExitCode;

use api::config::Config;
use api::server;

/// Exit code for configuration and usage errors (research R12).
const CONFIG_ERROR: u8 = 2;

fn main() -> ExitCode {
    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(CONFIG_ERROR);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("cannot start the async runtime: {error}");
            return ExitCode::FAILURE;
        }
    };
    match std::env::args().nth(1).as_deref() {
        None | Some("serve") => match runtime.block_on(server::run(config)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                tracing::error!(%error, "server failed");
                eprintln!("{error}");
                match error {
                    // A bad DATABASE_URL is a configuration error (research R12).
                    server::RunError::DatabaseUrl(_) => ExitCode::from(CONFIG_ERROR),
                    _ => ExitCode::FAILURE,
                }
            }
        },
        Some("healthcheck") => {
            if runtime.block_on(server::healthcheck(&config)) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some(other) => {
            eprintln!("unknown command {other:?}; use `serve` or `healthcheck`");
            ExitCode::from(CONFIG_ERROR)
        }
    }
}
