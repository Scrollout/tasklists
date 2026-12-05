//! RFC 9457 problem details as `application/problem+json` responses.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value};

use crate::problem_types::{self, ProblemType};

/// Seconds a client should wait after `storage-unavailable` (research R8).
pub const STORAGE_RETRY_AFTER_SECONDS: u64 = 5;

/// The media type of problem responses.
pub const PROBLEM_JSON: &str = "application/problem+json";

/// One problem response.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    kind: ProblemType,
    detail: Option<String>,
    extensions: Map<String, Value>,
    retry_after_seconds: Option<u64>,
}

impl Problem {
    #[must_use]
    pub fn new(kind: &ProblemType) -> Self {
        Self {
            kind: *kind,
            detail: None,
            extensions: Map::new(),
            retry_after_seconds: None,
        }
    }

    /// A human-readable explanation of this occurrence.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// An extension member (e.g. `errors`, `currentTask`, `retryAfterSeconds`).
    #[must_use]
    pub fn with_extension(mut self, name: &str, value: Value) -> Self {
        self.extensions.insert(name.to_owned(), value);
        self
    }

    /// Adds a `Retry-After` header.
    #[must_use]
    pub const fn with_retry_after(mut self, seconds: u64) -> Self {
        self.retry_after_seconds = Some(seconds);
        self
    }

    /// `503 storage-unavailable` with `Retry-After` (FR-013, FR-014).
    #[must_use]
    pub fn storage_unavailable() -> Self {
        Self::new(&problem_types::STORAGE_UNAVAILABLE).with_retry_after(STORAGE_RETRY_AFTER_SECONDS)
    }

    /// The HTTP status.
    #[must_use]
    pub const fn status(&self) -> StatusCode {
        self.kind.status
    }

    fn body(&self) -> Value {
        let mut body = Map::new();
        body.insert("type".to_owned(), Value::from(self.kind.uri));
        body.insert("title".to_owned(), Value::from(self.kind.title));
        body.insert("status".to_owned(), Value::from(self.kind.status.as_u16()));
        if let Some(detail) = &self.detail {
            body.insert("detail".to_owned(), Value::from(detail.as_str()));
        }
        body.extend(self.extensions.clone());
        Value::Object(body)
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let mut response = (self.kind.status, self.body().to_string()).into_response();
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON));
        if let Some(seconds) = self.retry_after_seconds {
            headers.insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

/// Replaces bodies of `413` and `408` responses produced by middleware (body limit, timeout)
/// with problem JSON.
pub async fn middleware_problems(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let response = next.run(request).await;
    let is_problem = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes() == PROBLEM_JSON.as_bytes());
    if is_problem {
        return response;
    }
    match response.status() {
        StatusCode::PAYLOAD_TOO_LARGE => {
            Problem::new(&problem_types::PAYLOAD_TOO_LARGE).into_response()
        }
        StatusCode::REQUEST_TIMEOUT => {
            Problem::new(&problem_types::REQUEST_TIMEOUT).into_response()
        }
        _ => response,
    }
}
