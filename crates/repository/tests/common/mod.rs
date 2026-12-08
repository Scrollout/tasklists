//! Repository test harness: PostgreSQL 18 in a container (`testcontainers`), migrated, and a
//! shared Tokio runtime so pools and tests run on the same reactor.
#![allow(dead_code)] // Each test binary uses a different subset of these helpers.

use std::future::Future;
use std::net::TcpListener;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use domain::ports::{ResponseEncoder, StoredResponse, WriteRequest};
use domain::{IdempotencyKey, Task, TaskList, Timestamp};
use repository::{Database, DbSettings};
use testcontainers::ContainerAsync;
use testcontainers::core::ContainerPort;
use testcontainers_modules::postgres::Postgres;
use testkit::containers::{POSTGRES_PORT, start_postgres};
use testkit::{FixedClock, SequentialIds, a_fingerprint};
use tokio::io::AsyncBufReadExt;
use tokio::runtime::Runtime;

/// Package label on every test container (`tasklists.test=repository`).
const PACKAGE: &str = "repository";
/// Connections per test pool: enough for the widest concurrent batch.
const POOL_MAX: u32 = 32;
/// Pool wait before `StorageUnavailable`; mirrors the `DB_ACQUIRE_TIMEOUT_MS` default.
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_millis(2000);
/// Mirrors the `DB_STATEMENT_TIMEOUT_MS` default.
const STATEMENT_TIMEOUT: Duration = Duration::from_millis(2000);
/// Connection and statement wait of the shared pool (FR-007, research R7): under parallel load
/// (e.g. cargo-mutants runs two nextest runs at once) a connection can take longer than
/// `ACQUIRE_TIMEOUT`; the test then waits instead of failing.
pub const TEST_DB_WAIT: Duration = Duration::from_secs(30);
/// Longest wait for a restarted database to accept connections.
const RESTART_TIMEOUT: Duration = Duration::from_secs(60);
/// PostgreSQL's log line once it accepts connections.
const READY_LINE: &str = "database system is ready to accept connections";

/// One multi-thread runtime per test binary; every test body runs on it.
pub fn runtime() -> &'static Runtime {
    static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap()
    });
    &RUNTIME
}

/// Runs `future` to completion on the shared runtime.
pub fn run<F: Future>(future: F) -> F::Output {
    runtime().block_on(future)
}

pub fn settings(url: String, acquire_timeout: Duration) -> DbSettings {
    DbSettings {
        url,
        pool_max: POOL_MAX,
        acquire_timeout,
        statement_timeout: STATEMENT_TIMEOUT,
    }
}

fn url(port: u16) -> String {
    format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres")
}

async fn start_container(host_port: Option<u16>) -> ContainerAsync<Postgres> {
    start_postgres(PACKAGE, host_port).await
}

/// Settings of the shared pool: waits up to `TEST_DB_WAIT` for a connection and a statement.
fn shared_settings(url: String) -> DbSettings {
    DbSettings {
        statement_timeout: TEST_DB_WAIT,
        ..settings(url, TEST_DB_WAIT)
    }
}

/// Settings of an isolated pool: the product defaults, which the storage-failure tests wait on.
pub fn isolated_settings(url: String) -> DbSettings {
    settings(url, ACQUIRE_TIMEOUT)
}

async fn migrated(settings: DbSettings) -> Database {
    let db = Database::connect(&settings).unwrap();
    db.migrate().await.unwrap();
    db
}

/// The container shared by every test in this binary: its URL and a migrated pool.
async fn shared() -> &'static (ContainerAsync<Postgres>, Database, String) {
    static SHARED: tokio::sync::OnceCell<(ContainerAsync<Postgres>, Database, String)> =
        tokio::sync::OnceCell::const_new();
    SHARED
        .get_or_init(|| async {
            let container = start_container(None).await;
            let port = container
                .get_host_port_ipv4(ContainerPort::Tcp(POSTGRES_PORT))
                .await
                .unwrap();
            let db = migrated(shared_settings(url(port))).await;
            (container, db, url(port))
        })
        .await
}

/// A migrated database on one container shared by every test in this binary. Tests use their
/// own lists and keys, so they share no rows.
pub async fn shared_db() -> Database {
    shared().await.1.clone()
}

/// The connection URL of [`shared_db`], for tests that need their own connection settings.
pub async fn shared_db_url() -> String {
    shared().await.2.clone()
}

/// A database on its own container that a test can stop and restart. Used only by
/// storage-failure tests.
pub struct IsolatedDb {
    container: ContainerAsync<Postgres>,
    port: u16,
    pub db: Database,
}

impl IsolatedDb {
    pub async fn start() -> Self {
        let port = free_port();
        let container = start_container(Some(port)).await;
        let db = migrated(isolated_settings(url(port))).await;
        Self {
            container,
            port,
            db,
        }
    }

    pub async fn stop(&self) {
        self.container.stop().await.unwrap();
    }

    /// Starts the container again and waits for PostgreSQL to log that it is ready. Event
    /// driven: follows the container log, no sleeps.
    pub async fn restart(&self) {
        let before = String::from_utf8(self.container.stderr_to_vec().await.unwrap()).unwrap();
        let seen = before.matches(READY_LINE).count();
        self.container.start().await.unwrap();
        let mut lines = self.container.stderr(true).lines();
        let wait = async {
            let mut count = 0;
            while let Some(line) = lines.next_line().await.unwrap() {
                count += usize::from(line.contains(READY_LINE));
                if count > seen {
                    return;
                }
            }
            panic!("log ended before the database was ready");
        };
        tokio::time::timeout(RESTART_TIMEOUT, wait)
            .await
            .expect("database did not come back");
        assert!(
            self.db.ping().await,
            "database is not reachable after restart"
        );
    }
}

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Test IDs, keys, and clock for one test. Each test passes its own `seed`, so tests sharing a
/// database never generate the same IDs.
pub struct Ids {
    pub clock: Arc<FixedClock>,
    pub ids: SequentialIds,
}

impl Ids {
    pub fn seeded(seed: u64) -> Self {
        let clock = Arc::new(FixedClock::new());
        Self {
            ids: SequentialIds::new(seed, clock.clone()),
            clock,
        }
    }

    pub fn now(&self) -> Timestamp {
        domain::ports::Clock::now(self.clock.as_ref())
    }

    /// A write with a new key and a unique fingerprint.
    pub fn write(&self) -> WriteRequest {
        WriteRequest {
            key: self.ids.next_key(),
            fingerprint: a_fingerprint(),
            received_at: self.now(),
        }
    }

    /// A write reusing `key` with a new, different fingerprint.
    pub fn write_with_key(&self, key: IdempotencyKey) -> WriteRequest {
        WriteRequest {
            key,
            fingerprint: a_fingerprint(),
            received_at: self.now(),
        }
    }
}

/// Encodes entities as JSON-compatible text, as the HTTP adapter does (stored as `jsonb`).
pub struct JsonEncoder;

/// Status stored by [`JsonEncoder`].
pub const STORED_STATUS: u16 = 201;

impl ResponseEncoder<TaskList> for JsonEncoder {
    fn encode(&self, value: &TaskList) -> StoredResponse {
        StoredResponse {
            status: STORED_STATUS,
            body: format!("{{\"id\":\"{}\"}}", value.id()),
        }
    }
}

impl ResponseEncoder<Task> for JsonEncoder {
    fn encode(&self, value: &Task) -> StoredResponse {
        StoredResponse {
            status: STORED_STATUS,
            body: format!("{{\"id\":\"{}\"}}", value.id()),
        }
    }
}

// Row checks through test-only query files (tests/queries/*.sql); no SQL in Rust.

pub async fn count_tasks_by_list(db: &Database, list: domain::ListId) -> i64 {
    sqlx::query_file!("tests/queries/count_tasks_by_list.sql", list.as_uuid())
        .fetch_one(db.pool())
        .await
        .unwrap()
        .count
}

pub async fn count_orphan_tasks(db: &Database) -> i64 {
    sqlx::query_file!("tests/queries/count_orphan_tasks.sql")
        .fetch_one(db.pool())
        .await
        .unwrap()
        .count
}

pub async fn count_idempotency_keys(db: &Database, keys: &[IdempotencyKey]) -> i64 {
    let keys: Vec<uuid::Uuid> = keys.iter().map(IdempotencyKey::as_uuid).collect();
    sqlx::query_file!("tests/queries/count_idempotency_keys.sql", &keys)
        .fetch_one(db.pool())
        .await
        .unwrap()
        .count
}

pub async fn count_task_lists(db: &Database, ids: &[domain::ListId]) -> i64 {
    let ids: Vec<uuid::Uuid> = ids.iter().map(domain::ListId::as_uuid).collect();
    sqlx::query_file!("tests/queries/count_task_lists.sql", &ids)
        .fetch_one(db.pool())
        .await
        .unwrap()
        .count
}

pub async fn task_count_column(db: &Database, list: domain::ListId) -> i64 {
    i64::from(
        sqlx::query_file!("tests/queries/list_task_count_column.sql", list.as_uuid())
            .fetch_one(db.pool())
            .await
            .unwrap()
            .task_count,
    )
}

pub async fn positions(db: &Database, list: domain::ListId) -> Vec<i64> {
    sqlx::query_file!("tests/queries/positions_by_list.sql", list.as_uuid())
        .fetch_all(db.pool())
        .await
        .unwrap()
        .into_iter()
        .map(|row| i64::from(row.position))
        .collect()
}

/// Parses stored JSON text, so comparisons ignore `jsonb` formatting.
pub fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}
