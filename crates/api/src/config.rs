//! Runtime configuration (constitution Principle IX, research R12): loaded once at start from
//! environment variables into one typed, validated struct. Defaults live only here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use axum::http::HeaderName;
use repository::DbSettings;
use repository::sweeper::SweepSettings;
use thiserror::Error;
use tracing_subscriber::EnvFilter;

use crate::rate_limit::RateLimitSettings;

/// A missing or invalid variable. The message names the variable.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("configuration error: {variable}: {reason}")]
pub struct ConfigError {
    variable: &'static str,
    reason: String,
}

impl ConfigError {
    /// The environment variable at fault.
    #[must_use]
    pub const fn variable(&self) -> &'static str {
        self.variable
    }
}

/// Typed, validated runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `DATABASE_URL` (required).
    pub database_url: String,
    /// `LISTEN_ADDR`.
    pub listen_addr: SocketAddr,
    /// `METRICS_ADDR`: the internal listener that serves `/metrics`; never publish its port.
    pub metrics_addr: SocketAddr,
    /// `STATIC_DIR`: the UI build.
    pub static_dir: PathBuf,
    /// `DB_POOL_MAX`.
    pub db_pool_max: u32,
    /// `DB_ACQUIRE_TIMEOUT_MS`.
    pub db_acquire_timeout: Duration,
    /// `DB_STATEMENT_TIMEOUT_MS`.
    pub db_statement_timeout: Duration,
    /// `REQUEST_TIMEOUT_MS`.
    pub request_timeout: Duration,
    /// `HEADER_READ_TIMEOUT_MS`: time to receive a complete request head; also bounds idle
    /// keep-alive connections.
    pub header_read_timeout: Duration,
    /// `REQUEST_BODY_LIMIT_BYTES`.
    pub request_body_limit_bytes: usize,
    /// `SHUTDOWN_GRACE_SECONDS`.
    pub shutdown_grace: Duration,
    /// `RATE_LIMIT_MAX_CHANGES` (FR-024).
    pub rate_limit_max_changes: usize,
    /// `RATE_LIMIT_WINDOW_SECONDS` (FR-024).
    pub rate_limit_window: Duration,
    /// `RATE_LIMIT_MAX_CLIENTS`.
    pub rate_limit_max_clients: usize,
    /// `RATE_LIMIT_CLIENT_IP_HEADER`, lowercased; unset → socket peer address.
    pub rate_limit_client_ip_header: Option<String>,
    /// `IDEMPOTENCY_TTL_HOURS`.
    pub idempotency_ttl: Duration,
    /// `IDEMPOTENCY_SWEEP_INTERVAL_SECONDS`.
    pub idempotency_sweep_interval: Duration,
    /// `IDEMPOTENCY_SWEEP_BATCH_SIZE`.
    pub idempotency_sweep_batch_size: u32,
    /// `LOG_LEVEL`: a `tracing` filter, e.g. `info` or `api=debug,info`.
    pub log_level: String,
}

const SECONDS_PER_HOUR: u64 = 3600;

impl Config {
    pub const DEFAULT_LISTEN_ADDR: &str = "0.0.0.0:8080";
    pub const DEFAULT_METRICS_ADDR: &str = "127.0.0.1:9090";
    pub const DEFAULT_STATIC_DIR: &str = "/app/ui";
    pub const DEFAULT_DB_POOL_MAX: u32 = 10;
    pub const DEFAULT_DB_ACQUIRE_TIMEOUT_MS: u64 = 2000;
    pub const DEFAULT_DB_STATEMENT_TIMEOUT_MS: u64 = 2000;
    pub const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 5000;
    pub const DEFAULT_HEADER_READ_TIMEOUT_MS: u64 = 5000;
    pub const DEFAULT_REQUEST_BODY_LIMIT_BYTES: usize = 16_384;
    pub const DEFAULT_SHUTDOWN_GRACE_SECONDS: u64 = 10;
    pub const DEFAULT_RATE_LIMIT_MAX_CHANGES: usize = 30;
    pub const DEFAULT_RATE_LIMIT_WINDOW_SECONDS: u64 = 60;
    pub const DEFAULT_RATE_LIMIT_MAX_CLIENTS: usize = 10_000;
    pub const DEFAULT_IDEMPOTENCY_TTL_HOURS: u64 = 24;
    pub const DEFAULT_IDEMPOTENCY_SWEEP_INTERVAL_SECONDS: u64 = 600;
    pub const DEFAULT_IDEMPOTENCY_SWEEP_BATCH_SIZE: u32 = 1000;
    pub const DEFAULT_LOG_LEVEL: &str = "info";

    /// Loads from the process environment.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] naming the first missing or invalid variable.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_vars(std::env::vars())
    }

    /// Loads from the given variables only. Empty values count as unset.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] naming the first missing or invalid variable.
    pub fn from_vars(
        vars: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, ConfigError> {
        Self::load(&Env::new(vars))
    }

    /// Every variable the configuration reads, in reading order (for `compose.yaml` and
    /// `.env.example` checks).
    #[must_use]
    pub fn variables() -> Vec<&'static str> {
        // An empty environment stops at the first required variable; supply it so every read
        // happens. The value only has to pass the URL check.
        let env = Env::new([(String::from("DATABASE_URL"), String::from("postgres://"))]);
        let _ = Self::load(&env);
        env.read.into_inner()
    }

    fn load(env: &Env) -> Result<Self, ConfigError> {
        Ok(Self {
            database_url: env.database_url("DATABASE_URL")?,
            listen_addr: env.parsed("LISTEN_ADDR", Self::DEFAULT_LISTEN_ADDR)?,
            metrics_addr: env.parsed("METRICS_ADDR", Self::DEFAULT_METRICS_ADDR)?,
            static_dir: PathBuf::from(env.text("STATIC_DIR", Self::DEFAULT_STATIC_DIR)),
            db_pool_max: env.positive("DB_POOL_MAX", Self::DEFAULT_DB_POOL_MAX)?,
            db_acquire_timeout: Duration::from_millis(
                env.positive("DB_ACQUIRE_TIMEOUT_MS", Self::DEFAULT_DB_ACQUIRE_TIMEOUT_MS)?,
            ),
            db_statement_timeout: Duration::from_millis(env.positive(
                "DB_STATEMENT_TIMEOUT_MS",
                Self::DEFAULT_DB_STATEMENT_TIMEOUT_MS,
            )?),
            request_timeout: Duration::from_millis(
                env.positive("REQUEST_TIMEOUT_MS", Self::DEFAULT_REQUEST_TIMEOUT_MS)?,
            ),
            header_read_timeout: Duration::from_millis(env.positive(
                "HEADER_READ_TIMEOUT_MS",
                Self::DEFAULT_HEADER_READ_TIMEOUT_MS,
            )?),
            request_body_limit_bytes: env.positive(
                "REQUEST_BODY_LIMIT_BYTES",
                Self::DEFAULT_REQUEST_BODY_LIMIT_BYTES,
            )?,
            shutdown_grace: Duration::from_secs(env.positive(
                "SHUTDOWN_GRACE_SECONDS",
                Self::DEFAULT_SHUTDOWN_GRACE_SECONDS,
            )?),
            rate_limit_max_changes: env.positive(
                "RATE_LIMIT_MAX_CHANGES",
                Self::DEFAULT_RATE_LIMIT_MAX_CHANGES,
            )?,
            rate_limit_window: Duration::from_secs(env.positive(
                "RATE_LIMIT_WINDOW_SECONDS",
                Self::DEFAULT_RATE_LIMIT_WINDOW_SECONDS,
            )?),
            rate_limit_max_clients: env.positive(
                "RATE_LIMIT_MAX_CLIENTS",
                Self::DEFAULT_RATE_LIMIT_MAX_CLIENTS,
            )?,
            rate_limit_client_ip_header: env.header_name("RATE_LIMIT_CLIENT_IP_HEADER")?,
            idempotency_ttl: env
                .hours("IDEMPOTENCY_TTL_HOURS", Self::DEFAULT_IDEMPOTENCY_TTL_HOURS)?,
            idempotency_sweep_interval: Duration::from_secs(env.positive(
                "IDEMPOTENCY_SWEEP_INTERVAL_SECONDS",
                Self::DEFAULT_IDEMPOTENCY_SWEEP_INTERVAL_SECONDS,
            )?),
            idempotency_sweep_batch_size: env.positive(
                "IDEMPOTENCY_SWEEP_BATCH_SIZE",
                Self::DEFAULT_IDEMPOTENCY_SWEEP_BATCH_SIZE,
            )?,
            log_level: env.log_level("LOG_LEVEL", Self::DEFAULT_LOG_LEVEL)?,
        })
    }

    /// Database connection settings.
    #[must_use]
    pub fn db_settings(&self) -> DbSettings {
        DbSettings {
            url: self.database_url.clone(),
            pool_max: self.db_pool_max,
            acquire_timeout: self.db_acquire_timeout,
            statement_timeout: self.db_statement_timeout,
        }
    }

    /// Rate limiter settings (FR-024).
    #[must_use]
    pub const fn rate_limit_settings(&self) -> RateLimitSettings {
        RateLimitSettings {
            max_changes: self.rate_limit_max_changes,
            window: self.rate_limit_window,
            max_clients: self.rate_limit_max_clients,
        }
    }

    /// Idempotency key sweeper settings.
    #[must_use]
    pub fn sweep_settings(&self) -> SweepSettings {
        SweepSettings {
            ttl: time::Duration::try_from(self.idempotency_ttl).unwrap_or(time::Duration::MAX),
            interval: self.idempotency_sweep_interval,
            batch_size: self.idempotency_sweep_batch_size,
        }
    }
}

/// Environment variables (empty values dropped) and the names read so far.
struct Env {
    vars: HashMap<String, String>,
    read: RefCell<Vec<&'static str>>,
}

impl Env {
    fn new(vars: impl IntoIterator<Item = (String, String)>) -> Self {
        Self {
            vars: vars.into_iter().filter(|(_, v)| !v.is_empty()).collect(),
            read: RefCell::new(Vec::new()),
        }
    }

    fn get(&self, name: &'static str) -> Option<&str> {
        self.read.borrow_mut().push(name);
        self.vars.get(name).map(String::as_str)
    }

    fn text(&self, name: &'static str, default: &str) -> String {
        self.get(name).unwrap_or(default).to_owned()
    }

    fn invalid(variable: &'static str, reason: impl Into<String>) -> ConfigError {
        ConfigError {
            variable,
            reason: reason.into(),
        }
    }

    fn parsed<T: FromStr>(&self, name: &'static str, default: &str) -> Result<T, ConfigError> {
        let value = self.get(name).unwrap_or(default);
        value
            .parse()
            .map_err(|_| Self::invalid(name, format!("invalid value {value:?}")))
    }

    fn positive<T>(&self, name: &'static str, default: T) -> Result<T, ConfigError>
    where
        T: FromStr + PartialOrd + Default,
    {
        let Some(value) = self.get(name) else {
            return Ok(default);
        };
        match value.parse::<T>() {
            Ok(parsed) if parsed > T::default() => Ok(parsed),
            _ => Err(Self::invalid(
                name,
                format!("must be a positive integer, got {value:?}"),
            )),
        }
    }

    fn database_url(&self, name: &'static str) -> Result<String, ConfigError> {
        let Some(url) = self.get(name) else {
            return Err(Self::invalid(name, "is required"));
        };
        if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            Ok(url.to_owned())
        } else {
            Err(Self::invalid(name, "must be a postgres:// URL"))
        }
    }

    /// A positive number of hours whose seconds fit in `u64`.
    fn hours(&self, name: &'static str, default: u64) -> Result<Duration, ConfigError> {
        self.positive(name, default)?
            .checked_mul(SECONDS_PER_HOUR)
            .map(Duration::from_secs)
            .ok_or_else(|| Self::invalid(name, "too many hours"))
    }

    fn header_name(&self, name: &'static str) -> Result<Option<String>, ConfigError> {
        self.get(name)
            .map(|value| {
                HeaderName::from_bytes(value.as_bytes())
                    .map(|header| header.as_str().to_owned())
                    .map_err(|_| Self::invalid(name, format!("not a header name: {value:?}")))
            })
            .transpose()
    }

    fn log_level(&self, name: &'static str, default: &str) -> Result<String, ConfigError> {
        let value = self.get(name).unwrap_or(default);
        EnvFilter::try_new(value)
            .map(|_| value.to_owned())
            .map_err(|error| Self::invalid(name, error.to_string()))
    }
}
