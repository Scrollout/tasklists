//! API test harness: configuration, a PostgreSQL 18 container, and a real HTTP server on a
//! free local port.
#![allow(dead_code)] // Each test binary uses a different subset of these helpers.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use api::app::AppState;
use api::config::Config;
use domain::ports::Clock;
use repository::Database;
use testcontainers::core::ContainerPort;
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, ImageExt};
use testcontainers_modules::postgres::Postgres;
use testkit::{FixedClock, SequentialIds};
use tokio::net::TcpListener;
use tokio::sync::OnceCell;

const POSTGRES_TAG: &str = "18-alpine";
const POSTGRES_PORT: u16 = 5432;
/// Label on every test container, so `just test` can remove leftovers.
pub const CONTAINER_LABEL: (&str, &str) = ("tasklists.test", "api");
/// A database address nothing listens on: connections are refused at once.
pub const UNREACHABLE_DATABASE_URL: &str = "postgres://postgres:postgres@127.0.0.1:1/postgres";

/// `Config` from only the given variables (plus nothing from the real environment).
/// Variables a child process needs so its coverage is counted: `LLVM_PROFILE_FILE` under
/// `cargo llvm-cov`, none otherwise. Tests that clear the environment pass these on.
pub fn coverage_env() -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(name, _)| name == "LLVM_PROFILE_FILE")
        .collect()
}

pub fn config_from(vars: &[(&str, &str)]) -> Config {
    Config::from_vars(vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))).unwrap()
}

/// Test configuration: database URL, static directory, and extra variables.
pub fn test_config(database_url: &str, static_dir: &Path, extra: &[(&str, &str)]) -> Config {
    let static_dir = static_dir.to_str().unwrap();
    let mut vars = vec![("DATABASE_URL", database_url), ("STATIC_DIR", static_dir)];
    vars.extend_from_slice(extra);
    config_from(&vars)
}

pub struct TestContainerDb {
    pub container: ContainerAsync<Postgres>,
    pub url: String,
}

pub async fn start_postgres() -> TestContainerDb {
    let container = Postgres::default()
        .with_tag(POSTGRES_TAG)
        .with_label(CONTAINER_LABEL.0, CONTAINER_LABEL.1)
        .start()
        .await
        .unwrap();
    let port = container
        .get_host_port_ipv4(ContainerPort::Tcp(POSTGRES_PORT))
        .await
        .unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    TestContainerDb { container, url }
}

/// A new container with the schema migrated (for tests that stop their database).
pub async fn start_migrated_postgres() -> TestContainerDb {
    let db = start_postgres().await;
    let config = config_from(&[("DATABASE_URL", &db.url)]);
    Database::connect(&config.db_settings())
        .unwrap()
        .migrate()
        .await
        .unwrap();
    db
}

/// URL of a migrated database on one container shared by every test in this binary.
pub async fn shared_database_url() -> String {
    static SHARED: OnceCell<TestContainerDb> = OnceCell::const_new();
    let db = SHARED
        .get_or_init(|| async {
            let db = start_postgres().await;
            let config = config_from(&[("DATABASE_URL", &db.url)]);
            let database = Database::connect(&config.db_settings()).unwrap();
            database.migrate().await.unwrap();
            db
        })
        .await;
    db.url.clone()
}

/// Deterministic clock and IDs injected into the app.
pub struct Injected {
    pub clock: Arc<FixedClock>,
    pub ids: Arc<SequentialIds>,
}

impl Injected {
    pub fn seeded(seed: u64) -> Self {
        let clock = Arc::new(FixedClock::new());
        Self {
            ids: Arc::new(SequentialIds::new(seed, clock.clone())),
            clock,
        }
    }

    pub fn now(&self) -> domain::Timestamp {
        self.clock.now()
    }
}

/// App state with the injected clock and IDs.
pub fn state(config: Config, injected: &Injected) -> AppState {
    let database = Database::connect(&config.db_settings()).unwrap();
    AppState::new(config, database)
        .with_clock(injected.clock.clone())
        .with_id_generators(injected.ids.clone(), injected.ids.clone())
}

/// An HTTP server running the app on a free local port, stopped on drop.
pub struct TestServer {
    pub base: String,
    /// The internal listener that serves `/metrics`.
    pub metrics_base: String,
    shutdown: Option<tokio::sync::watch::Sender<bool>>,
}

impl TestServer {
    pub async fn start(state: AppState) -> Self {
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
            .await
            .unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let metrics_listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
            .await
            .unwrap();
        let metrics_base = format!("http://{}", metrics_listener.local_addr().unwrap());
        let (tx, rx) = tokio::sync::watch::channel(false);
        let router = api::app::router(state);
        let mut main_stop = rx.clone();
        tokio::spawn(async move {
            api::server::serve(listener, router, async move {
                let _ = main_stop.wait_for(|stop| *stop).await;
            })
            .await
            .unwrap();
        });
        let mut metrics_stop = rx;
        tokio::spawn(async move {
            api::server::serve(metrics_listener, api::app::metrics_router(), async move {
                let _ = metrics_stop.wait_for(|stop| *stop).await;
            })
            .await
            .unwrap();
        });
        Self {
            base,
            metrics_base,
            shutdown: Some(tx),
        }
    }

    /// `path` on the internal metrics listener.
    pub fn metrics_url(&self, path: &str) -> String {
        format!("{}{path}", self.metrics_base)
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(true);
        }
    }
}

/// HTTP client without automatic decompression or redirects.
pub fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
}

/// A new idempotency key header value.
pub fn key(injected: &Injected) -> String {
    injected.ids.next_key().to_string()
}

pub async fn problem(response: reqwest::Response) -> serde_json::Value {
    assert_eq!(
        response.headers()["content-type"],
        "application/problem+json",
        "problem responses use application/problem+json"
    );
    response.json().await.unwrap()
}

/// The problem type URI for `slug`, from the single source in `api::problem_types`.
pub fn type_uri(problem: &api::problem_types::ProblemType) -> &'static str {
    problem.uri
}

/// A directory with no UI build (for API-only tests).
pub fn empty_static_dir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}
