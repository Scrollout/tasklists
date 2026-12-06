//! A task: one item in exactly one task list.

use std::num::NonZeroU32;

#[cfg(verus_only)]
use vstd::prelude::*;

use crate::errors::{InvalidVersion, StaleVersion};
use crate::ids::{ListId, TaskId};
use crate::task_list::TaskList;
use crate::time::Timestamp;
use crate::title::TaskTitle;
#[cfg(verus_only)]
use crate::verus_specs::{SPEC_MAX_TASKS, SPEC_MAX_VERSION};

/// Whether a task is open or done (FR-005, FR-017, FR-020).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(verus_only, verus_verify)]
pub enum TaskStatus {
    /// Not done yet. Every new task starts open.
    Open,
    /// Done.
    Done,
}

impl TaskStatus {
    /// Stable wire and storage name: `open` or `done`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
        }
    }

    /// Parses `open` or `done`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "open" => Some(Self::Open),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

/// Optimistic-concurrency version of a task: starts at 1, +1 per accepted status change
/// (FR-018, research R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(verus_only, verus_verify)]
pub struct Version(NonZeroU32);

#[cfg_attr(verus_only, verus_verify)]
impl Version {
    /// The version of a new task.
    // Verus warns that this attribute "has no effect"; without it, Verus rejects the constructor
    // (`Version` is opaque outside `domain::task`). Keep it.
    #[cfg_attr(verus_only, verus_verify(external))]
    pub const INITIAL: Self = Self(NonZeroU32::MIN);

    // Trusted: the body calls `NonZeroU32::saturating_add` (assumed in `verus-trusted`, TL-8);
    // the statement ties the constant to the spec constant, and unit tests cover the value.
    /// The largest version: the largest value storage holds (`i32::MAX`, a PostgreSQL
    /// `integer`). Mirrored in OpenAPI `maximum` of `Task.version` and in the `If-Match`
    /// pattern.
    #[cfg_attr(verus_only, verus_verify(external_body))]
    #[cfg_attr(verus_only, verus_spec(ensures Self::MAX.get() == SPEC_MAX_VERSION))]
    pub const MAX: Self = Self(NonZeroU32::MIN.saturating_add(i32::MAX.unsigned_abs() - 1));

    /// A version from a positive integer.
    ///
    /// # Errors
    ///
    /// [`InvalidVersion`] if `value` is 0 or above [`Self::MAX`].
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                1 <= value && value <= SPEC_MAX_VERSION ==> ( // 001 FR-018, 002 FR-003
                    r matches Ok(v) && v.get() == value
                ),
                !(1 <= value && value <= SPEC_MAX_VERSION) ==> r is Err, // 001 FR-018, 002 FR-003
        )
    )]
    pub fn new(value: u32) -> Result<Self, InvalidVersion> {
        match NonZeroU32::new(value) {
            Some(number) if number.get() <= Self::MAX.0.get() => Ok(Self(number)),
            _ => Err(InvalidVersion),
        }
    }

    /// The version number.
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }

    /// The version after one more accepted change, or `None` after [`Self::MAX`].
    #[cfg_attr(verus_only, verus_verify)]
    #[must_use]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                self.get() < SPEC_MAX_VERSION ==> ( // 001 FR-018, 002 FR-002
                    r matches Some(v) && v.get() == self.get() + 1
                ),
                self.get() >= SPEC_MAX_VERSION ==> r.is_none(), // 001 FR-018, 002 FR-003
        )
    )]
    pub const fn next(self) -> Option<Self> {
        if self.0.get() >= Self::MAX.0.get() {
            return None;
        }
        // Below `MAX`, so one more never saturates.
        Some(Self(self.0.saturating_add(1)))
    }
}

/// Position of a task in its list: `1..=TaskList::MAX_TASKS`, assigned once (FR-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(verus_only, verus_verify)]
pub struct Position(u8);

#[cfg_attr(verus_only, verus_verify)]
impl Position {
    /// A position from `1..=TaskList::MAX_TASKS`, or `None`.
    #[must_use]
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                1 <= value && value <= SPEC_MAX_TASKS ==> ( // 001 FR-010, 002 FR-004
                    r matches Some(p) && p.get() == value
                ),
                !(1 <= value && value <= SPEC_MAX_TASKS) ==> r.is_none(), // 001 FR-010, 002 FR-004
        )
    )]
    pub fn new(value: usize) -> Option<Self> {
        if (1..=TaskList::MAX_TASKS).contains(&value) {
            match u8::try_from(value) {
                Ok(number) => Some(Self(number)),
                Err(_) => None,
            }
        } else {
            None
        }
    }

    /// The position number.
    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    #[cfg_attr(verus_only, verus_spec(r => returns self.get()))]
    pub const fn get(self) -> usize {
        self.0 as usize
    }
}

/// All fields of a task, for rebuilding one from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskParts {
    pub id: TaskId,
    pub list_id: ListId,
    pub title: TaskTitle,
    pub position: Position,
    pub status: TaskStatus,
    pub version: Version,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A task in a list.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(verus_only, verus_verify)]
pub struct Task {
    id: TaskId,
    list_id: ListId,
    title: TaskTitle,
    position: Position,
    status: TaskStatus,
    version: Version,
    created_at: Timestamp,
    updated_at: Timestamp,
}

// `Task::new` has no `self`: attribute style needs `verus_verify` on its `impl` block.
#[cfg_attr(verus_only, verus_verify)]
impl Task {
    // Trusted: the body reads `Version::INITIAL` (a `NonZeroU32` constant Verus has no spec for);
    // the statement only says the new task keeps its list and position (TL-10).
    /// A new open task at version 1 (FR-005).
    #[must_use]
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(verus_only, verifier::external_body)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                r.list_id() == list_id && r.position() == position,
        )
    )]
    pub fn new(
        id: TaskId,
        list_id: ListId,
        title: TaskTitle,
        position: Position,
        now: Timestamp,
    ) -> Self {
        Self {
            id,
            list_id,
            title,
            position,
            status: TaskStatus::Open,
            version: Version::INITIAL,
            created_at: now,
            updated_at: now,
        }
    }
}

impl Task {
    /// Rebuilds a task from stored fields. Every field is already a checked value object.
    #[must_use]
    pub fn from_parts(parts: TaskParts) -> Self {
        let TaskParts {
            id,
            list_id,
            title,
            position,
            status,
            version,
            created_at,
            updated_at,
        } = parts;
        Self {
            id,
            list_id,
            title,
            position,
            status,
            version,
            created_at,
            updated_at,
        }
    }

    /// Sets the status if `expected` is the current version, then bumps the version and
    /// `updated_at` (FR-017, FR-020; research R4). Setting the status the task already has is
    /// accepted and still bumps the version: the client's intent was based on a version, so
    /// every accepted change produces a new one and all clients detect it (invariants I7, I8).
    ///
    /// # Errors
    ///
    /// [`StaleVersion`] if `expected` is not the current version (FR-018), or if the version is
    /// already [`Version::MAX`] and cannot advance. The task is left unchanged.
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                expected.get() != old(self).version().get() ==> ( // 001 FR-018, 002 FR-001
                    r is Err && *final(self) == *old(self)
                ),
                (expected.get() == old(self).version().get() // 001 FR-017/FR-020, 002 FR-002
                    && old(self).version().get() < SPEC_MAX_VERSION) ==> (
                    r is Ok
                        && final(self).status() == status
                        && final(self).version().get() == old(self).version().get() + 1
                        && final(self).updated_at() == now
                        && final(self).id() == old(self).id()
                        && final(self).list_id() == old(self).list_id()
                        && final(self).title() == old(self).title()
                        && final(self).position() == old(self).position()
                        && final(self).created_at() == old(self).created_at()
                ),
                (expected.get() == old(self).version().get() // 001 FR-018, 002 FR-003
                    && old(self).version().get() >= SPEC_MAX_VERSION) ==> (
                    r is Err && *final(self) == *old(self)
                ),
        )
    )]
    pub fn change_status(
        &mut self,
        status: TaskStatus,
        expected: Version,
        now: Timestamp,
    ) -> Result<(), StaleVersion> {
        if expected.0.get() != self.version.0.get() {
            return Err(StaleVersion);
        }
        match self.version.next() {
            Some(next) => {
                self.status = status;
                self.version = next;
                self.updated_at = now;
                Ok(())
            }
            None => Err(StaleVersion),
        }
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn id(&self) -> TaskId {
        self.id
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    #[cfg_attr(verus_only, verus_spec(r => returns self.list_id()))]
    pub const fn list_id(&self) -> ListId {
        self.list_id
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn title(&self) -> &TaskTitle {
        &self.title
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    #[cfg_attr(verus_only, verus_spec(r => returns self.position()))]
    pub const fn position(&self) -> Position {
        self.position
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn status(&self) -> TaskStatus {
        self.status
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn created_at(&self) -> Timestamp {
        self.created_at
    }

    #[must_use]
    #[cfg_attr(verus_only, verus_verify(dual_spec))]
    pub const fn updated_at(&self) -> Timestamp {
        self.updated_at
    }
}
