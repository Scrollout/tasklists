//! Principle IX: each limit in the OpenAPI document equals its domain constant.

use domain::{ListTitle, TaskList, TaskTitle};
use serde_yaml::Value;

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
