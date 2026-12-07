//! Child process of the container-cleanup tests (`tests/containers.rs`): starts a test
//! container through the testkit wrapper, then ends as the first argument says.
//!
//! Usage: `container-child <mode> <package label> [exit code]`
//!
//! Modes:
//! - `pass`: end normally.
//! - `panic`: panic in `main`.
//! - `wait`: print `ready`, then wait for a signal.
//! - `isolated`: also start a container on its own mapped host port, then end normally.
//! - `engine-failure`: cleanup uses an engine that fails every call; exit with the given code.
//!
//! Before each container request the child prints `creating` on stdout, so a test can
//! interrupt it during creation. After the containers started it prints `started`.
//! Like a test harness, it keeps its containers in a static: they are never dropped.

use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::Arc;

use testkit::containers::engine::FakeEngine;
use testkit::containers::{start_postgres, use_engine};

const USAGE: &str =
    "usage: container-child <pass|panic|wait|isolated|engine-failure> <package> [code]";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(mode), Some(package)) = (args.next(), args.next()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let code: u8 = args.next().and_then(|c| c.parse().ok()).unwrap_or(0);
    if mode == "engine-failure" {
        use_engine(Arc::new(FakeEngine::failing()));
    }

    println!("creating");
    keep(start_postgres(&package, None).await);
    if mode == "isolated" {
        println!("creating");
        let port = TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        keep(start_postgres(&package, Some(port)).await);
    }
    println!("started");

    match mode.as_str() {
        "pass" | "isolated" => ExitCode::SUCCESS,
        "panic" => panic!("the test run failed"),
        "wait" => {
            println!("ready");
            loop {
                std::thread::park();
            }
        }
        "engine-failure" => ExitCode::from(code),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Holds a container for the life of the process, as a harness does in a static.
fn keep<T: Send + 'static>(container: T) {
    static KEPT: std::sync::Mutex<Vec<Box<dyn std::any::Any + Send>>> =
        std::sync::Mutex::new(Vec::new());
    KEPT.lock().unwrap().push(Box::new(container));
}
