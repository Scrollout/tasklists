//! Problem type identifiers (constitution Principle IX): the single source of every RFC 9457
//! `type` URI, documented in `openapi/openapi.yaml` (research R7).

use axum::http::StatusCode;

/// The base URI as a literal, so `concat!` can build each type URI from it.
macro_rules! base_uri {
    () => {
        "https://tasklists.example/problems/"
    };
}

macro_rules! problem_uri {
    ($slug:literal) => {
        concat!(base_uri!(), $slug)
    };
}

/// Base of every problem type URI in [`ALL`].
pub const BASE_URI: &str = base_uri!();

/// One kind of problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProblemType {
    pub uri: &'static str,
    pub title: &'static str,
    pub status: StatusCode,
}

pub const VALIDATION_FAILED: ProblemType = ProblemType {
    uri: problem_uri!("validation-failed"),
    title: "The request has invalid fields",
    status: StatusCode::UNPROCESSABLE_ENTITY,
};
pub const MALFORMED_REQUEST: ProblemType = ProblemType {
    uri: problem_uri!("malformed-request"),
    title: "The request is malformed",
    status: StatusCode::BAD_REQUEST,
};
pub const IDEMPOTENCY_KEY_MISSING: ProblemType = ProblemType {
    uri: problem_uri!("idempotency-key-missing"),
    title: "The Idempotency-Key header is required",
    status: StatusCode::BAD_REQUEST,
};
pub const IDEMPOTENCY_KEY_REUSED: ProblemType = ProblemType {
    uri: problem_uri!("idempotency-key-reused"),
    title: "The Idempotency-Key was used for a different request",
    status: StatusCode::UNPROCESSABLE_ENTITY,
};
pub const LIST_NOT_FOUND: ProblemType = ProblemType {
    uri: problem_uri!("list-not-found"),
    title: "The list does not exist",
    status: StatusCode::NOT_FOUND,
};
pub const TASK_NOT_FOUND: ProblemType = ProblemType {
    uri: problem_uri!("task-not-found"),
    title: "The task does not exist",
    status: StatusCode::NOT_FOUND,
};
pub const LIST_FULL: ProblemType = ProblemType {
    uri: problem_uri!("list-full"),
    title: "The list is full",
    status: StatusCode::CONFLICT,
};
pub const PRECONDITION_REQUIRED: ProblemType = ProblemType {
    uri: problem_uri!("precondition-required"),
    title: "The If-Match header is required",
    status: StatusCode::PRECONDITION_REQUIRED,
};
pub const TASK_CHANGED: ProblemType = ProblemType {
    uri: problem_uri!("task-changed"),
    title: "The task was changed by another user",
    status: StatusCode::PRECONDITION_FAILED,
};
pub const RATE_LIMITED: ProblemType = ProblemType {
    uri: problem_uri!("rate-limited"),
    title: "Too many requests",
    status: StatusCode::TOO_MANY_REQUESTS,
};
pub const STORAGE_UNAVAILABLE: ProblemType = ProblemType {
    uri: problem_uri!("storage-unavailable"),
    title: "Storage is unavailable; nothing was stored or loaded",
    status: StatusCode::SERVICE_UNAVAILABLE,
};
pub const PAYLOAD_TOO_LARGE: ProblemType = ProblemType {
    uri: problem_uri!("payload-too-large"),
    title: "The request body is too large",
    status: StatusCode::PAYLOAD_TOO_LARGE,
};

/// Every problem type of the API contract.
pub const ALL: &[ProblemType] = &[
    VALIDATION_FAILED,
    MALFORMED_REQUEST,
    IDEMPOTENCY_KEY_MISSING,
    IDEMPOTENCY_KEY_REUSED,
    LIST_NOT_FOUND,
    TASK_NOT_FOUND,
    LIST_FULL,
    PRECONDITION_REQUIRED,
    TASK_CHANGED,
    RATE_LIMITED,
    STORAGE_UNAVAILABLE,
    PAYLOAD_TOO_LARGE,
];

/// Generic problems with no extra semantics (RFC 9457 `about:blank`): unknown routes and
/// methods, and request timeouts.
pub const NOT_FOUND: ProblemType = ProblemType {
    uri: "about:blank",
    title: "Not Found",
    status: StatusCode::NOT_FOUND,
};
pub const METHOD_NOT_ALLOWED: ProblemType = ProblemType {
    uri: "about:blank",
    title: "Method Not Allowed",
    status: StatusCode::METHOD_NOT_ALLOWED,
};
pub const REQUEST_TIMEOUT: ProblemType = ProblemType {
    uri: "about:blank",
    title: "Request Timeout",
    status: StatusCode::REQUEST_TIMEOUT,
};

/// Every generic problem type.
pub const GENERIC: &[ProblemType] = &[NOT_FOUND, METHOD_NOT_ALLOWED, REQUEST_TIMEOUT];
