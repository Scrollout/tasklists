//! Tasklists domain: entities, value objects, invariants, and repository ports.
//! CI probe for 002 T034 (Rust-only change): this pull request is closed, never merged.
//!
//! Pure by design (constitution Principle IV): no I/O, no async runtime, no framework, and no
//! database crate. Code here never panics; `unwrap` and `expect` are denied.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Proof code (constitution XI): `verus_only` is set by `cargo verus` alone, so builds never see it.
#[cfg(verus_only)]
use verus_trusted as _;
#[cfg(verus_only)]
use vstd::prelude::*;

pub mod errors;
pub mod ids;
pub mod ports;
pub mod task;
pub mod task_list;
pub mod time;
pub mod title;
#[cfg(verus_only)]
pub mod verus_specs;

pub use errors::{
    InvalidId, InvalidIdempotencyKey, InvalidStoredData, InvalidVersion, StaleVersion,
    StorageUnavailable,
};
pub use ids::{IdempotencyKey, ListId, TaskId};
pub use task::{Position, Task, TaskStatus, Version};
pub use task_list::{ListFull, TaskList};
pub use time::Timestamp;
pub use title::{ListTitle, TaskTitle, TitleError};
