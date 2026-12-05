//! A task: one item in exactly one task list.

use std::num::NonZeroU32;

use crate::errors::{InvalidVersion, StaleVersion};
use crate::ids::{ListId, TaskId};
use crate::task_list::TaskList;
use crate::time::Timestamp;
use crate::title::TaskTitle;

/// Whether a task is open or done (FR-005, FR-017, FR-020).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
pub struct Version(NonZeroU32);

impl Version {
    /// The version of a new task.
    pub const INITIAL: Self = Self(NonZeroU32::MIN);

    /// The largest version: the largest value storage holds (`i32::MAX`, a PostgreSQL
    /// `integer`). Mirrored in OpenAPI `maximum` of `Task.version` and in the `If-Match`
    /// pattern.
    pub const MAX: Self =
        Self(NonZeroU32::new(i32::MAX.unsigned_abs()).expect("i32::MAX is positive"));

    /// A version from a positive integer.
    ///
    /// # Errors
    ///
    /// [`InvalidVersion`] if `value` is 0 or above [`Self::MAX`].
    pub fn new(value: u32) -> Result<Self, InvalidVersion> {
        NonZeroU32::new(value)
            .filter(|value| *value <= Self::MAX.0)
            .map(Self)
            .ok_or(InvalidVersion)
    }

    /// The version number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }

    /// The version after one more accepted change, or `None` after [`Self::MAX`].
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        if self.0.get() >= Self::MAX.0.get() {
            return None;
        }
        match self.0.checked_add(1) {
            Some(next) => Some(Self(next)),
            None => None,
        }
    }
}

/// Position of a task in its list: `1..=TaskList::MAX_TASKS`, assigned once (FR-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position(u8);

impl Position {
    /// A position from `1..=TaskList::MAX_TASKS`, or `None`.
    #[must_use]
    pub fn new(value: usize) -> Option<Self> {
        if (1..=TaskList::MAX_TASKS).contains(&value) {
            u8::try_from(value).ok().map(Self)
        } else {
            None
        }
    }

    /// The position number.
    #[must_use]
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

impl Task {
    /// A new open task at version 1 (FR-005).
    #[must_use]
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
    pub fn change_status(
        &mut self,
        status: TaskStatus,
        expected: Version,
        now: Timestamp,
    ) -> Result<(), StaleVersion> {
        if expected != self.version {
            return Err(StaleVersion);
        }
        let next = self.version.next().ok_or(StaleVersion)?;
        self.status = status;
        self.version = next;
        self.updated_at = now;
        Ok(())
    }

    #[must_use]
    pub const fn id(&self) -> TaskId {
        self.id
    }

    #[must_use]
    pub const fn list_id(&self) -> ListId {
        self.list_id
    }

    #[must_use]
    pub const fn title(&self) -> &TaskTitle {
        &self.title
    }

    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    #[must_use]
    pub const fn status(&self) -> TaskStatus {
        self.status
    }

    #[must_use]
    pub const fn version(&self) -> Version {
        self.version
    }

    #[must_use]
    pub const fn created_at(&self) -> Timestamp {
        self.created_at
    }

    #[must_use]
    pub const fn updated_at(&self) -> Timestamp {
        self.updated_at
    }
}
