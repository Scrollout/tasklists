//! Tasklists use cases: one module per vertical slice, each with its command or query,
//! handler, and errors (constitution Principle IV). Depends on `domain` only.
#![forbid(unsafe_code)]

pub mod add_task;
pub mod create_list;
pub mod get_list;
pub mod set_task_status;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

use domain::ports::StoredResponse;

/// Result of an idempotent write: stored now, or replayed from an earlier identical request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Written<T> {
    /// Stored by this request.
    Created(T),
    /// The same request was stored before; this is its stored response (FR-015).
    Replayed(StoredResponse),
}
