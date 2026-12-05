//! Request extractors for writes: `Idempotency-Key`, a JSON body with unknown fields rejected,
//! and the request fingerprint (research R3).

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::http::{HeaderMap, StatusCode};
use domain::IdempotencyKey;
use domain::ports::RequestFingerprint;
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

/// Reads the `Idempotency-Key` header: missing → `idempotency-key-missing`; not a UUID →
/// `malformed-request`.
///
/// # Errors
///
/// The problem to return.
pub fn idempotency_key(headers: &HeaderMap) -> Result<IdempotencyKey, Problem> {
    let value = headers
        .get(IDEMPOTENCY_KEY)
        .ok_or_else(|| Problem::new(&problem_types::IDEMPOTENCY_KEY_MISSING))?;
    value
        .to_str()
        .ok()
        .and_then(|text| IdempotencyKey::parse(text).ok())
        .ok_or_else(|| {
            Problem::new(&problem_types::MALFORMED_REQUEST)
                .with_detail("Idempotency-Key must be a UUID")
        })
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
        let body = serde_json::from_slice(&bytes).map_err(|error| {
            Problem::new(&problem_types::MALFORMED_REQUEST).with_detail(error.to_string())
        })?;
        Ok(Self {
            key,
            body,
            fingerprint: RequestFingerprint {
                method,
                path,
                body: bytes.to_vec(),
            },
        })
    }
}
