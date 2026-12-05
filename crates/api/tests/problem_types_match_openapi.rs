//! Principle IX: the problem type URIs documented in the OpenAPI document are exactly those in
//! `api::problem_types`, so the UI can generate its list from the document.

use std::collections::BTreeSet;

use api::problem_types;
use serde_yaml::Value;

fn openapi() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi/openapi.yaml");
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn documented_problem_types_match_the_constants_module() {
    let doc = openapi();
    let documented: BTreeSet<&str> = doc["components"]["schemas"]["Problem"]["properties"]["type"]
        ["enum"]
        .as_sequence()
        .expect("Problem.type lists its URIs in an enum")
        .iter()
        .map(|uri| uri.as_str().expect("a URI string"))
        .collect();
    let defined: BTreeSet<&str> = problem_types::ALL
        .iter()
        .chain(problem_types::GENERIC)
        .map(|problem| problem.uri)
        .collect();
    assert_eq!(documented, defined);
}

/// Statuses that middleware can produce on any `/lists` operation, whatever the handler.
const MIDDLEWARE_STATUSES: [&str; 1] = ["408"];

#[test]
fn every_api_operation_documents_the_middleware_statuses() {
    let doc = openapi();
    let paths = doc["paths"].as_mapping().expect("paths");
    for (path, item) in paths {
        let path = path.as_str().expect("path string");
        if !path.starts_with("/lists") {
            continue;
        }
        for (method, operation) in item.as_mapping().expect("path item") {
            let Some(responses) = operation.get("responses") else {
                continue; // `parameters` at path level
            };
            for status in MIDDLEWARE_STATUSES {
                assert!(
                    responses.get(status).is_some(),
                    "{method:?} {path} does not document {status}"
                );
            }
        }
    }
}

#[test]
fn every_contract_type_shares_the_base_uri() {
    for problem in problem_types::ALL {
        assert!(
            problem.uri.starts_with(problem_types::BASE_URI),
            "{} outside {}",
            problem.uri,
            problem_types::BASE_URI
        );
    }
}
