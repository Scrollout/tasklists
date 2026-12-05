//! Request extractors for writes: `Idempotency-Key`, `If-Match`, a JSON body with unknown
//! fields rejected, and the request fingerprint (research R3, R4).

use axum::body::Bytes;
use axum::extract::rejection::PathRejection;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::{HeaderMap, StatusCode, header};
use domain::ports::RequestFingerprint;
use domain::{IdempotencyKey, Version};
use serde::de::DeserializeOwned;

use crate::problem::Problem;
use crate::problem_types;

/// Header carrying the client's idempotency key.
pub const IDEMPOTENCY_KEY: &str = "idempotency-key";

/// A write request: key, parsed body, and fingerprint.
#[derive(Debug)]
pub struct Write<T> {
    pub key: IdempotencyKey,
    pub body: T,
    pub fingerprint: RequestFingerprint,
}

/// Reads the `Idempotency-Key` header: missing → `idempotency-key-missing`; not a UUID, or sent
/// more than once → `malformed-request`.
///
/// # Errors
///
/// The problem to return.
pub fn idempotency_key(headers: &HeaderMap) -> Result<IdempotencyKey, Problem> {
    let mut values = headers.get_all(IDEMPOTENCY_KEY).iter();
    let value = values
        .next()
        .ok_or_else(|| Problem::new(&problem_types::IDEMPOTENCY_KEY_MISSING))?;
    let malformed = || {
        Problem::new(&problem_types::MALFORMED_REQUEST)
            .with_detail("Idempotency-Key must be one UUID")
    };
    if values.next().is_some() {
        return Err(malformed());
    }
    value
        .to_str()
        .ok()
        .and_then(|text| IdempotencyKey::parse(text).ok())
        .ok_or_else(malformed)
}

/// Most digits of a version in `If-Match`: `Version::MAX` has 10.
const MAX_VERSION_DIGITS: usize = 10;

/// Reads `If-Match: "<version>"` (research R4): missing → `precondition-required` (`428`);
/// anything but one quoted version from 1 to `Version::MAX` → `malformed-request` (`400`).
/// Weak tags, `*`, and tag lists are malformed: a status change names exactly one version.
///
/// # Errors
///
/// The problem to return.
pub fn if_match_version(headers: &HeaderMap) -> Result<Version, Problem> {
    let mut values = headers.get_all(header::IF_MATCH).iter();
    let value = values
        .next()
        .ok_or_else(|| Problem::new(&problem_types::PRECONDITION_REQUIRED))?;
    let malformed = || {
        Problem::new(&problem_types::MALFORMED_REQUEST)
            .with_detail("If-Match must be one quoted task version, e.g. \"3\"")
    };
    if values.next().is_some() {
        return Err(malformed());
    }
    let digits = value
        .to_str()
        .ok()
        .and_then(|text| text.strip_prefix('"'))
        .and_then(|text| text.strip_suffix('"'))
        .ok_or_else(malformed)?;
    let well_formed = (1..=MAX_VERSION_DIGITS).contains(&digits.len())
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && !digits.starts_with('0');
    if !well_formed {
        return Err(malformed());
    }
    digits
        .parse::<u32>()
        .ok()
        .and_then(|number| Version::new(number).ok())
        .ok_or_else(malformed)
}

impl<T, S> FromRequest<S> for Write<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Problem;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let key = idempotency_key(request.headers())?;
        let method = request.method().as_str().to_owned();
        let path = request.uri().path().to_owned();
        // Any write carries it into the fingerprint; create-list and add-task have no
        // `If-Match`, so their fingerprints stay as before unless a client sends one.
        let if_match = request
            .headers()
            .get(header::IF_MATCH)
            .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
        let bytes = Bytes::from_request(request, state)
            .await
            .map_err(|rejection| {
                if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    Problem::new(&problem_types::PAYLOAD_TOO_LARGE)
                } else {
                    Problem::new(&problem_types::MALFORMED_REQUEST)
                        .with_detail(rejection.body_text())
                }
            })?;
        let malformed =
            |detail: String| Problem::new(&problem_types::MALFORMED_REQUEST).with_detail(detail);
        // The contract requires an object; serde would also accept a sequence for a struct.
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|error| malformed(error.to_string()))?;
        if !value.is_object() {
            return Err(malformed("the body must be a JSON object".to_owned()));
        }
        let body = serde_json::from_value(value).map_err(|error| malformed(error.to_string()))?;
        Ok(Self {
            key,
            body,
            fingerprint: RequestFingerprint {
                method,
                path,
                body: bytes.to_vec(),
                if_match,
            },
        })
    }
}

/// Path parameters as text. A rejection (e.g. a non-UTF-8 ID such as `%FF`) is the same
/// `malformed-request` problem as an ID that is not a UUID.
#[derive(Debug)]
pub struct PathIds<T>(pub T);

impl<T, S> FromRequestParts<S> for PathIds<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = Problem;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        axum::extract::Path::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Path(ids)| Self(ids))
            .map_err(|_: PathRejection| {
                Problem::new(&problem_types::MALFORMED_REQUEST)
                    .with_detail("path parameters must be UUIDs")
            })
    }
}
