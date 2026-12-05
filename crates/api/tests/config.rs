//! Runtime configuration (constitution Principle IX, research R12).

mod common;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use api::config::Config;
use assert_cmd::Command;

const URL: &str = "postgres://user:password@localhost:5432/tasklists";

fn load(vars: &[(&str, &str)]) -> Result<Config, api::config::ConfigError> {
    Config::from_vars(vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())))
}

#[test]
fn empty_environment_names_database_url() {
    let error = load(&[]).unwrap_err();
    assert_eq!(error.variable(), "DATABASE_URL");
    assert!(error.to_string().contains("DATABASE_URL"));
}

#[test]
fn defaults_equal_research_r12() {
    let config = load(&[("DATABASE_URL", URL)]).unwrap();
    assert_eq!(config.database_url, URL);
    assert_eq!(
        config.listen_addr,
        "0.0.0.0:8080".parse::<SocketAddr>().unwrap()
    );
    assert_eq!(
        config.metrics_addr,
        "127.0.0.1:9090".parse::<SocketAddr>().unwrap()
    );
    assert_eq!(config.static_dir, PathBuf::from("/app/ui"));
    assert_eq!(config.db_pool_max, 10);
    assert_eq!(config.db_acquire_timeout, Duration::from_millis(2000));
    assert_eq!(config.db_statement_timeout, Duration::from_millis(2000));
    assert_eq!(config.request_timeout, Duration::from_millis(5000));
    assert_eq!(config.header_read_timeout, Duration::from_millis(5000));
    assert_eq!(config.request_body_limit_bytes, 16_384);
    assert_eq!(config.shutdown_grace, Duration::from_secs(10));
    assert_eq!(config.rate_limit_max_changes, 30);
    assert_eq!(config.rate_limit_window, Duration::from_secs(60));
    assert_eq!(config.rate_limit_max_clients, 10_000);
    assert_eq!(config.rate_limit_client_ip_header, None);
    assert_eq!(config.idempotency_ttl, Duration::from_hours(24));
    assert_eq!(config.idempotency_sweep_interval, Duration::from_secs(600));
    assert_eq!(config.idempotency_sweep_batch_size, 1000);
    assert_eq!(config.log_level, "info");
}

#[test]
fn each_invalid_value_names_its_variable() {
    let invalid = [
        ("DATABASE_URL", "not-a-url"),
        ("LISTEN_ADDR", "x"),
        ("METRICS_ADDR", "x"),
        ("DB_POOL_MAX", "0"),
        ("DB_ACQUIRE_TIMEOUT_MS", "-1"),
        ("DB_STATEMENT_TIMEOUT_MS", "soon"),
        ("REQUEST_TIMEOUT_MS", "0"),
        ("HEADER_READ_TIMEOUT_MS", "0"),
        ("REQUEST_BODY_LIMIT_BYTES", "0"),
        ("SHUTDOWN_GRACE_SECONDS", "ten"),
        ("RATE_LIMIT_MAX_CHANGES", "0"),
        ("RATE_LIMIT_WINDOW_SECONDS", "0"),
        ("RATE_LIMIT_MAX_CLIENTS", "0"),
        ("RATE_LIMIT_CLIENT_IP_HEADER", "bad header"),
        ("IDEMPOTENCY_TTL_HOURS", "0"),
        // Hours × 3600 overflows u64: rejected, not wrapped to a tiny TTL.
        ("IDEMPOTENCY_TTL_HOURS", "5124095576030432"),
        ("IDEMPOTENCY_SWEEP_INTERVAL_SECONDS", "0"),
        ("IDEMPOTENCY_SWEEP_BATCH_SIZE", "0"),
        ("LOG_LEVEL", "loud=[["),
    ];
    for (variable, value) in invalid {
        let mut vars = vec![("DATABASE_URL", URL)];
        if variable == "DATABASE_URL" {
            vars.clear();
        }
        vars.push((variable, value));
        let error = load(&vars).unwrap_err();
        assert_eq!(error.variable(), variable, "value {value:?}");
        assert!(error.to_string().contains(variable));
    }
}

#[test]
fn values_override_defaults() {
    let config = load(&[
        ("DATABASE_URL", URL),
        ("RATE_LIMIT_MAX_CHANGES", "1000"),
        ("RATE_LIMIT_CLIENT_IP_HEADER", "X-Forwarded-For"),
        ("LISTEN_ADDR", "127.0.0.1:9000"),
        ("METRICS_ADDR", "0.0.0.0:9191"),
    ])
    .unwrap();
    assert_eq!(config.rate_limit_max_changes, 1000);
    assert_eq!(
        config.rate_limit_client_ip_header.as_deref(),
        Some("x-forwarded-for")
    );
    assert_eq!(config.listen_addr.port(), 9000);
    assert_eq!(config.metrics_addr.to_string(), "0.0.0.0:9191");
}

/// Exit code for configuration errors (research R12).
const CONFIG_ERROR_EXIT_CODE: i32 = 2;

#[test]
fn binary_exits_with_code_2_on_config_error() {
    let output = Command::new(assert_cmd::cargo::cargo_bin!("tasklists"))
        .env_clear()
        .envs(common::coverage_env())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(CONFIG_ERROR_EXIT_CODE));
    assert!(String::from_utf8_lossy(&output.stderr).contains("DATABASE_URL"));
}

#[test]
fn binary_exits_with_code_2_naming_database_url_when_the_url_does_not_parse() {
    // The scheme is right, but the password holds unescaped `/`, `?` and `#`.
    let output = Command::new(assert_cmd::cargo::cargo_bin!("tasklists"))
        .env_clear()
        .envs(common::coverage_env())
        .env(
            "DATABASE_URL",
            "postgres://tasklists:pa/ss?w#rd@db:5432/tasklists",
        )
        .env("LISTEN_ADDR", "127.0.0.1:0")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(CONFIG_ERROR_EXIT_CODE));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DATABASE_URL"), "stderr: {stderr}");
    assert!(!stderr.contains("pa/ss"), "password in stderr: {stderr}");
}
