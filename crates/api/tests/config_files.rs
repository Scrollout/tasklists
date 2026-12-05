//! Principle IX (runtime config): defaults live only in `Config`. `compose.yaml` forwards every
//! variable without a default of its own, and `.env.example` lists every variable without a
//! value, so an unset or empty variable always falls back to the `Config` default.

use std::collections::BTreeSet;

use api::config::Config;
use serde_yaml::Value;

/// Built by compose from `POSTGRES_PASSWORD`; never set directly.
const COMPOSED_VARIABLE: &str = "DATABASE_URL";
/// Fixed by compose for the container network, like `DATABASE_URL`: not a second default, since
/// `.env` cannot change it. Other containers scrape `/metrics` here; no host port publishes it.
const CONTAINER_TOPOLOGY: &[(&str, &str)] = &[("METRICS_ADDR", "0.0.0.0:9090")];
const API_SERVICES: &[&str] = &["api", "api-test", "api-contract"];

fn repo_file(name: &str) -> String {
    let path = format!("{}/../../{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

fn variables() -> BTreeSet<&'static str> {
    Config::variables().into_iter().collect()
}

fn pass_through(name: &str) -> String {
    format!("${{{name}:-}}")
}

#[test]
fn compose_forwards_every_variable_without_a_default() {
    let mut compose: Value = serde_yaml::from_str(&repo_file("compose.yaml")).unwrap();
    compose.apply_merge().unwrap();
    let shared = compose["x-api-env"]
        .as_mapping()
        .expect("x-api-env mapping");
    for name in variables() {
        let value = shared
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("x-api-env lacks {name}"));
        let topology = CONTAINER_TOPOLOGY.iter().find(|(known, _)| *known == name);
        if let Some((_, expected)) = topology {
            assert_eq!(value, *expected, "{name} is fixed by the container network");
        } else if name != COMPOSED_VARIABLE {
            assert_eq!(
                value,
                pass_through(name),
                "{name} must pass through unchanged"
            );
        }
    }
    for service in API_SERVICES {
        let environment = &compose["services"][*service]["environment"];
        for name in variables() {
            assert!(
                environment.get(name).is_some(),
                "service {service} does not receive {name}"
            );
        }
    }
}

#[test]
fn env_example_lists_every_variable_without_a_value() {
    let example = repo_file(".env.example");
    for name in variables() {
        let entry = format!("{name}=");
        let line = example
            .lines()
            .map(|line| line.trim_start_matches("# "))
            .find(|line| line.starts_with(&entry))
            .unwrap_or_else(|| panic!(".env.example lacks {name}"));
        if name != COMPOSED_VARIABLE {
            assert_eq!(line, entry, "{name} must have no value in .env.example");
        }
    }
}
