//! Errors shared across the domain and its ports.

use thiserror::Error;

#[cfg(verus_only)]
use vstd::prelude::*;

/// Storage could not be reached or failed; nothing was stored or loaded (FR-013, FR-014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("storage unavailable")]
pub struct StorageUnavailable;

/// A text value is not a valid list or task ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid ID")]
pub struct InvalidId;

/// A text value is not a valid idempotency key (any UUID is valid).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid idempotency key")]
pub struct InvalidIdempotencyKey;

/// A version is not an integer from 1 to `Version::MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid version")]
#[cfg_attr(verus_only, verus_verify)]
pub struct InvalidVersion;

/// A status change was based on a version other than the task's current one: another change
/// came first (FR-018, research R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the task changed since the given version")]
#[cfg_attr(verus_only, verus_verify)]
pub struct StaleVersion;

/// Stored data breaks a domain rule; it can only come from outside the domain's control.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("stored data breaks a domain rule: {0}")]
pub struct InvalidStoredData(pub &'static str);

impl InvalidStoredData {
    // Trusted constructor: the proofs see the error as an opaque value (no assumed behavior).
    /// The error for `reason`.
    #[must_use]
    #[cfg_attr(verus_only, verus_verify(external_body))]
    pub const fn new(reason: &'static str) -> Self {
        Self(reason)
    }
}
