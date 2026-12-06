//! The task list aggregate (FR-001, FR-005, FR-009, FR-010, FR-023).

use thiserror::Error;

#[cfg(verus_only)]
use vstd::prelude::*;

use crate::errors::InvalidStoredData;
use crate::ids::{ListId, TaskId};
use crate::task::{Position, Task};
use crate::time::Timestamp;
use crate::title::{ListTitle, TaskTitle};
#[cfg(verus_only)]
use crate::verus_specs::SPEC_MAX_TASKS;

/// The list already holds [`TaskList::MAX_TASKS`] tasks (FR-023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("list is full")]
#[cfg_attr(verus_only, verus_verify)]
pub struct ListFull;

/// A titled list of tasks in the order stored.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(verus_only, verus_verify)]
pub struct TaskList {
    id: ListId,
    title: ListTitle,
    created_at: Timestamp,
    tasks: Vec<Task>,
}

// The proved rules (limit and next position) form their own `impl` block: Verus checks every item
// of an annotated block.
#[cfg_attr(verus_only, verus_verify)]
impl TaskList {
    /// Most tasks in one list (FR-023). Mirrored in OpenAPI `maxItems` of `TaskList.tasks`.
    pub const MAX_TASKS: usize = 100;

    /// Whether a list holding `task_count` tasks can take one more. The repository applies the
    /// same rule under the list row lock (research R2).
    #[must_use]
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                r == (task_count < SPEC_MAX_TASKS), // 001 FR-023, 002 FR-005
        )
    )]
    pub const fn can_add(task_count: usize) -> bool {
        task_count < Self::MAX_TASKS
    }

    /// Position of the next task in a list holding `task_count` tasks.
    ///
    /// # Errors
    ///
    /// [`ListFull`] if the list cannot take another task.
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                task_count < SPEC_MAX_TASKS ==> ( // 001 FR-010, FR-023, 002 FR-004, FR-005
                    r matches Ok(p) && p.get() == task_count + 1
                ),
                task_count >= SPEC_MAX_TASKS ==> r is Err, // 001 FR-023, 002 FR-005
        )
    )]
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
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                old(self).task_seq().len() < SPEC_MAX_TASKS ==> ( // 001 FR-010, 002 FR-004
                    r is Ok
                        && final(self).task_seq().len() == old(self).task_seq().len() + 1
                        && final(self).task_seq().take(old(self).task_seq().len() as int)
                            == old(self).task_seq()
                        && final(self).task_seq().last().position().get()
                            == old(self).task_seq().len() + 1
                ),
                old(self).task_seq().len() >= SPEC_MAX_TASKS ==> ( // 001 FR-023, 002 FR-005
                    r is Err && *final(self) == *old(self)
                ),
        )
    )]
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
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            ensures
                stored_tasks_valid(id, tasks@) ==> ( // 001 FR-010, FR-023, 002 FR-004, FR-005
                    r matches Ok(list) && list.task_seq() == tasks@
                ),
                !stored_tasks_valid(id, tasks@) ==> ( // 001 FR-010, FR-023, 002 FR-004, FR-005
                    r is Err
                ),
        )
    )]
    pub fn restore(
        id: ListId,
        title: ListTitle,
        created_at: Timestamp,
        tasks: Vec<Task>,
    ) -> Result<Self, InvalidStoredData> {
        if tasks.len() > Self::MAX_TASKS {
            return Err(InvalidStoredData::new("more tasks than the limit"));
        }
        if let Some(reason) = Self::first_stored_fault(id, tasks.as_slice(), 0) {
            return Err(InvalidStoredData::new(reason));
        }
        Ok(Self {
            id,
            title,
            created_at,
            tasks,
        })
    }

    /// The first reason a stored task, from `index` on, breaks invariants I1 and I2 (a task of
    /// another list, or a position other than its index plus one), or `None`. Recursive: Verus
    /// proves loops only through annotations that this build cannot carry.
    #[cfg_attr(verus_only, verus_verify)]
    #[cfg_attr(
        verus_only,
        verus_spec(r =>
            requires
                index <= tasks@.len(),
            ensures
                r is None <==> ( // 001 FR-010, FR-023, 002 FR-004, FR-005
                    forall|i: int| index <= i < tasks@.len() ==> (
                        #[trigger] tasks@[i].list_id() == id
                            && tasks@[i].position().get() == i + 1
                    )
                ),
            decreases tasks@.len() - index,
        )
    )]
    fn first_stored_fault(id: ListId, tasks: &[Task], index: usize) -> Option<&'static str> {
        if index >= tasks.len() {
            return None;
        }
        let task = &tasks[index];
        if task.list_id() != id {
            return Some("task belongs to another list");
        }
        if task.position().get() != index + 1 {
            return Some("task positions are not 1..n");
        }
        Self::first_stored_fault(id, tasks, index + 1)
    }
}

// Spec-only helpers for the statements above (closed: they read private fields).
#[cfg(verus_only)]
verus! {

/// Whether `tasks` can be the stored tasks of list `id`: within the limit, all of this list,
/// positions `1..=n` in order (invariants I1-I4).
pub open spec fn stored_tasks_valid(id: ListId, tasks: Seq<Task>) -> bool {
    tasks.len() <= SPEC_MAX_TASKS
        && forall|i: int| 0 <= i < tasks.len() ==> (
            #[trigger] tasks[i].list_id() == id && tasks[i].position().get() == i + 1
        )
}

impl TaskList {
    /// The tasks as a sequence.
    pub closed spec fn task_seq(self) -> Seq<Task> {
        self.tasks@
    }
}

} // verus!

impl TaskList {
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
