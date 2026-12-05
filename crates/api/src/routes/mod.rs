//! HTTP routes. Handlers map requests to feature commands and feature results to responses.

pub mod health;
pub mod lists;
pub mod tasks;

use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use domain::TitleError;
use domain::ports::StoredResponse;
use serde_json::{Value, json};

use crate::dto::StoredIds;
use crate::problem::Problem;
use crate::problem_types;

/// `422 validation-failed` for an invalid `title` (FR-003, FR-004, FR-006, FR-007).
pub(crate) fn title_problem(error: TitleError) -> Problem {
    let item = match error {
        TitleError::Required => json!({ "field": "title", "code": "required" }),
        TitleError::InvalidCharacter => json!({ "field": "title", "code": "invalid-character" }),
        TitleError::TooLong { max } => {
            json!({ "field": "title", "code": "too-long", "limit": max })
        }
    };
    Problem::new(&problem_types::VALIDATION_FAILED)
        .with_extension("errors", Value::Array(vec![item]))
}

/// `400 malformed-request` for a path ID that is not a UUID.
pub(crate) fn malformed_id(name: &str) -> Problem {
    Problem::new(&problem_types::MALFORMED_REQUEST).with_detail(format!("{name} must be a UUID"))
}

/// A JSON response with a status, body text, and optional `Location`.
pub(crate) fn json_response(
    status: StatusCode,
    body: String,
    location: Option<String>,
) -> Response {
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    if let Some(location) = location.and_then(|l| HeaderValue::from_str(&l).ok()) {
        headers.insert(header::LOCATION, location);
    }
    response
}

/// Replays a stored response; `location` rebuilds its `Location` from the stored IDs.
pub(crate) fn replay(stored: StoredResponse, location: impl Fn(&StoredIds) -> String) -> Response {
    let status = StatusCode::from_u16(stored.status).unwrap_or(StatusCode::OK);
    let location = serde_json::from_str::<StoredIds>(&stored.body)
        .ok()
        .map(|ids| location(&ids));
    json_response(status, stored.body, location)
}

/// RFC 9457 problem for unknown API routes.
pub async fn not_found() -> Response {
    Problem::new(&problem_types::NOT_FOUND).into_response()
}

/// RFC 9457 problem for a known route with another method.
pub async fn method_not_allowed() -> Response {
    Problem::new(&problem_types::METHOD_NOT_ALLOWED).into_response()
}
