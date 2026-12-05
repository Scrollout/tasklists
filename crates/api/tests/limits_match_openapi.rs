//! Principle IX: each limit in the OpenAPI document equals its domain constant.

use domain::{ListTitle, TaskList, TaskTitle, Version};
use regex::Regex;
use serde_yaml::Value;

/// Base of the decimal digits in the `If-Match` pattern.
const DECIMAL_BASE: u64 = 10;

fn openapi() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi/openapi.yaml");
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn schema<'a>(doc: &'a Value, name: &str) -> &'a Value {
    &doc["components"]["schemas"][name]
}

fn as_usize(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("an integer limit")).unwrap()
}

#[test]
fn title_limits_match_the_domain() {
    let doc = openapi();
    assert_eq!(
        as_usize(&schema(&doc, "ListTitle")["x-max-graphemes"]),
        ListTitle::MAX_GRAPHEMES
    );
    assert_eq!(
        as_usize(&schema(&doc, "TaskTitle")["x-max-graphemes"]),
        TaskTitle::MAX_GRAPHEMES
    );
}

#[test]
fn task_limit_matches_the_domain() {
    let doc = openapi();
    assert_eq!(
        as_usize(&schema(&doc, "TaskList")["properties"]["tasks"]["maxItems"]),
        TaskList::MAX_TASKS
    );
    assert_eq!(
        as_usize(&schema(&doc, "Task")["properties"]["position"]["maximum"]),
        TaskList::MAX_TASKS
    );
}

#[test]
fn version_limit_matches_the_domain() {
    let doc = openapi();
    assert_eq!(
        schema(&doc, "Task")["properties"]["version"]["maximum"].as_u64(),
        Some(u64::from(Version::MAX.get()))
    );
    assert_eq!(
        schema(&doc, "Task")["properties"]["version"]["minimum"].as_u64(),
        Some(u64::from(Version::INITIAL.get()))
    );
}

#[test]
fn if_match_pattern_spans_exactly_the_version_range() {
    let doc = openapi();
    let parameters = doc["paths"]["/lists/{listId}/tasks/{taskId}/status"]["put"]["parameters"]
        .as_sequence()
        .unwrap();
    let if_match = parameters
        .iter()
        .find(|parameter| parameter["name"].as_str() == Some("If-Match"))
        .unwrap();
    let pattern = Regex::new(if_match["schema"]["pattern"].as_str().unwrap()).unwrap();
    let quoted = |n: u64| format!("\"{n}\"");
    let max = u64::from(Version::MAX.get());
    let min = u64::from(Version::INITIAL.get());
    for accepted in [min, min + 1, max / 2, max - 1, max] {
        assert!(pattern.is_match(&quoted(accepted)), "{accepted}");
    }
    for rejected in [min - 1, max + 1, max * 2, u64::from(u32::MAX)] {
        assert!(!pattern.is_match(&quoted(rejected)), "{rejected}");
    }
    // Each alternative of the pattern bounds one digit of `max`: step past each digit.
    let mut step = 1;
    while step <= max {
        assert!(
            pattern.is_match(&quoted(max - step + 1)),
            "{}",
            max - step + 1
        );
        assert!(!pattern.is_match(&quoted(max + step)), "{}", max + step);
        step *= DECIMAL_BASE;
    }
}
