//! The task list aggregate (FR-001, FR-005, FR-009, FR-010, FR-023).

use thiserror::Error;

use crate::errors::InvalidStoredData;
use crate::ids::{ListId, TaskId};
use crate::task::{Position, Task};
use crate::time::Timestamp;
use crate::title::{ListTitle, TaskTitle};

/// The list already holds [`TaskList::MAX_TASKS`] tasks (FR-023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("list is full")]
pub struct ListFull;

/// A titled list of tasks in the order stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskList {
    id: ListId,
    title: ListTitle,
    created_at: Timestamp,
    tasks: Vec<Task>,
}

impl TaskList {
    /// Most tasks in one list (FR-023). Mirrored in OpenAPI `maxItems` of `TaskList.tasks`.
    pub const MAX_TASKS: usize = 100;

    /// A new list with no tasks (FR-001).
    #[must_use]
    pub const fn create(id: ListId, title: ListTitle, now: Timestamp) -> Self {
        Self {
            id,
            title,
            created_at: now,
            tasks: Vec::new(),
        }
    }

    /// Whether a list holding `task_count` tasks can take one more. The repository applies the
    /// same rule under the list row lock (research R2).
    #[must_use]
    pub const fn can_add(task_count: usize) -> bool {
        task_count < Self::MAX_TASKS
    }

    /// Position of the next task in a list holding `task_count` tasks.
    ///
    /// # Errors
    ///
    /// [`ListFull`] if the list cannot take another task.
    pub fn next_position(task_count: usize) -> Result<Position, ListFull> {
        if Self::can_add(task_count) {
            Position::new(task_count + 1).ok_or(ListFull)
        } else {
            Err(ListFull)
        }
    }

    /// Appends a new open task at the end (FR-005, FR-010).
    ///
    /// # Errors
    ///
    /// [`ListFull`] if the list already holds [`Self::MAX_TASKS`] tasks.
    pub fn add_task(
        &mut self,
        id: TaskId,
        title: TaskTitle,
        now: Timestamp,
    ) -> Result<&Task, ListFull> {
        let position = Self::next_position(self.tasks.len())?;
        self.tasks
            .push(Task::new(id, self.id, title, position, now));
        self.tasks.last().ok_or(ListFull)
    }

    /// Rebuilds a list from storage, checking invariants I1–I4: every task belongs to this
    /// list, positions are exactly `1..=n`, and `n` is within the limit.
    ///
    /// # Errors
    ///
    /// [`InvalidStoredData`] if a stored task breaks an invariant.
    pub fn restore(
        id: ListId,
        title: ListTitle,
        created_at: Timestamp,
        tasks: Vec<Task>,
    ) -> Result<Self, InvalidStoredData> {
        if tasks.len() > Self::MAX_TASKS {
            return Err(InvalidStoredData("more tasks than the limit"));
        }
        for (index, task) in tasks.iter().enumerate() {
            if task.list_id() != id {
                return Err(InvalidStoredData("task belongs to another list"));
            }
            if task.position().get() != index + 1 {
                return Err(InvalidStoredData("task positions are not 1..n"));
            }
        }
        Ok(Self {
            id,
            title,
            created_at,
            tasks,
        })
    }

    #[must_use]
    pub const fn id(&self) -> ListId {
        self.id
    }

    #[must_use]
    pub const fn title(&self) -> &ListTitle {
        &self.title
    }

    #[must_use]
    pub const fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// Tasks ordered by position, oldest first (FR-010).
    #[must_use]
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// The task `id` of this list, to change its status. A task's own methods cannot break the
    /// list's invariants: its list, position, and title never change.
    pub fn task_mut(&mut self, id: TaskId) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|task| task.id() == id)
    }
}
