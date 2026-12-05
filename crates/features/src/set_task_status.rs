//! Mark a task done or open (FR-017 to FR-020; research R4).

use domain::ports::{
    Clock, RequestFingerprint, ResponseEncoder, SetTaskStatusOutcome, StatusChange,
    TaskListRepository, WriteRequest,
};
use domain::{IdempotencyKey, ListId, StorageUnavailable, Task, TaskId, TaskStatus, Version};
use thiserror::Error;

use crate::Written;

/// Command: set the status of the task `task_id` in the list `list_id`, based on the version
/// the client last loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetTaskStatus {
    pub list_id: ListId,
    pub task_id: TaskId,
    pub status: TaskStatus,
    /// The client's `If-Match` version.
    pub expected: Version,
    pub key: IdempotencyKey,
    pub fingerprint: RequestFingerprint,
}

/// Why the status was not changed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SetTaskStatusError {
    /// No task with this ID in this list.
    #[error("task not found")]
    TaskNotFound,
    /// Another change came first; the current task, so the client can show it (FR-018).
    #[error("the task changed since the given version")]
    Stale(Task),
    #[error("idempotency key reused with a different request")]
    KeyReused,
    #[error("storage unavailable")]
    StorageUnavailable,
}

impl From<StorageUnavailable> for SetTaskStatusError {
    fn from(_: StorageUnavailable) -> Self {
        Self::StorageUnavailable
    }
}

/// Changes the status as a compare-and-set on the version, or replays the stored response for
/// a repeated request.
///
/// # Errors
///
/// See [`SetTaskStatusError`]. Nothing is stored on error (FR-019).
pub async fn set_task_status<R: TaskListRepository>(
    repo: &R,
    clock: &dyn Clock,
    encoder: &dyn ResponseEncoder<Task>,
    command: SetTaskStatus,
) -> Result<Written<Task>, SetTaskStatusError> {
    let now = clock.now();
    let change = StatusChange {
        status: command.status,
        expected: command.expected,
        at: now,
    };
    let write = WriteRequest {
        key: command.key,
        fingerprint: command.fingerprint,
        received_at: now,
    };
    match repo
        .set_task_status(command.list_id, command.task_id, change, &write, encoder)
        .await?
    {
        SetTaskStatusOutcome::Changed(task) => Ok(Written::Created(task)),
        SetTaskStatusOutcome::Replayed(response) => Ok(Written::Replayed(response)),
        SetTaskStatusOutcome::NotFound => Err(SetTaskStatusError::TaskNotFound),
        SetTaskStatusOutcome::Stale(current) => Err(SetTaskStatusError::Stale(current)),
        SetTaskStatusOutcome::KeyReused => Err(SetTaskStatusError::KeyReused),
    }
}
