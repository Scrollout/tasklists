//! PostgreSQL adapters for the domain ports (constitution Principle IV). The only crate that
//! depends on `sqlx` (Principle IX); SQL lives in `queries/*.sql` and `migrations/*.sql`.
//!
//! Every connection, timeout, or I/O error maps to [`domain::StorageUnavailable`] (research R8).
#![forbid(unsafe_code)]

mod idempotency;
mod pg_task_list_repository;
mod rows;
pub mod sweeper;

use std::str::FromStr;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use thiserror::Error;

pub use pg_task_list_repository::PgTaskListRepository;

/// Connection settings, taken from the API's `Config` (research R12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbSettings {
    /// `postgres://` connection URL.
    pub url: String,
    /// Most pooled connections (`DB_POOL_MAX`).
    pub pool_max: u32,
    /// Wait for a pooled connection before failing (`DB_ACQUIRE_TIMEOUT_MS`).
    pub acquire_timeout: Duration,
    /// Per-statement limit, set on each connection (`DB_STATEMENT_TIMEOUT_MS`).
    pub statement_timeout: Duration,
}

/// The database URL could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid database URL")]
pub struct InvalidDatabaseUrl;

/// Applying migrations failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("migration failed: {0}")]
pub struct MigrationFailed(pub String);

/// The database: a connection pool plus the adapters built on it.
#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Builds a lazy pool: no connection is opened until first use.
    ///
    /// # Errors
    ///
    /// [`InvalidDatabaseUrl`] if `settings.url` cannot be parsed.
    pub fn connect(settings: &DbSettings) -> Result<Self, InvalidDatabaseUrl> {
        let statement_timeout = settings.statement_timeout.as_millis().to_string();
        let options = PgConnectOptions::from_str(&settings.url)
            .map_err(|_| InvalidDatabaseUrl)?
            .options([("statement_timeout", statement_timeout.as_str())]);
        let pool = PgPoolOptions::new()
            .max_connections(settings.pool_max)
            .acquire_timeout(settings.acquire_timeout)
            .connect_lazy_with(options);
        Ok(Self { pool })
    }

    /// Applies the migrations embedded at build time (Principle X) under the `SQLx` migration
    /// lock, so concurrent starts are safe.
    ///
    /// # Errors
    ///
    /// [`MigrationFailed`] if the database is unreachable or a migration fails.
    pub async fn migrate(&self) -> Result<(), MigrationFailed> {
        sqlx::migrate!("./migrations")
            .run(&self.pool)
            .await
            .map_err(|error| MigrationFailed(error.to_string()))
    }

    /// Whether the database answers within the acquire timeout (`/health/ready`).
    pub async fn ping(&self) -> bool {
        match self.pool.acquire().await {
            Ok(mut connection) => sqlx::Connection::ping(&mut *connection).await.is_ok(),
            Err(_) => false,
        }
    }

    /// The task list repository on this pool.
    #[must_use]
    pub fn task_lists(&self) -> PgTaskListRepository {
        PgTaskListRepository::new(self.pool.clone())
    }

    /// Closes the pool, waiting for checked-out connections to return.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    /// The pool, for this crate's integration tests only (row checks through test query files).
    #[doc(hidden)]
    #[must_use]
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}
