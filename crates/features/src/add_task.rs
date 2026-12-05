//! Add a task to the end of a list (FR-005 to FR-008, FR-012, FR-013, FR-015, FR-016, FR-023).

use domain::ports::{
    AddTaskOutcome, Clock, NewTask, RequestFingerprint, ResponseEncoder, TaskIdGenerator,
    TaskListRepository, WriteRequest,
};
use domain::{IdempotencyKey, ListId, StorageUnavailable, Task, TaskTitle, TitleError};
use thiserror::Error;

use crate::Written;

/// Command: add a task titled `title` to the list `list_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddTask {
    pub list_id: ListId,
    /// Title as entered; trimmed and checked here.
    pub title: String,
    pub key: IdempotencyKey,
    pub fingerprint: RequestFingerprint,
}

/// Why a task was not added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AddTaskError {
    #[error("invalid title: {0}")]
    InvalidTitle(#[from] TitleError),
    #[error("list not found")]
    ListNotFound,
    #[error("list is full")]
    ListFull,
    #[error("idempotency key reused with a different request")]
    KeyReused,
    #[error("storage unavailable")]
    StorageUnavailable,
}

impl From<StorageUnavailable> for AddTaskError {
    fn from(_: StorageUnavailable) -> Self {
        Self::StorageUnavailable
    }
}

/// Appends a task, or replays the stored response for a repeated request.
///
/// # Errors
///
/// See [`AddTaskError`]. Nothing is stored on error.
pub async fn add_task<R: TaskListRepository>(
    repo: &R,
    clock: &dyn Clock,
    ids: &dyn TaskIdGenerator,
    encoder: &dyn ResponseEncoder<Task>,
    command: AddTask,
) -> Result<Written<Task>, AddTaskError> {
    let title = TaskTitle::parse(&command.title)?;
    let now = clock.now();
    let task = NewTask {
        id: ids.next_task_id(),
        title,
        created_at: now,
    };
    let write = WriteRequest {
        key: command.key,
        fingerprint: command.fingerprint,
        received_at: now,
    };
    match repo
        .add_task(command.list_id, task, &write, encoder)
        .await?
    {
        AddTaskOutcome::Created(task) => Ok(Written::Created(task)),
        AddTaskOutcome::Replayed(response) => Ok(Written::Replayed(response)),
        AddTaskOutcome::NotFound => Err(AddTaskError::ListNotFound),
        AddTaskOutcome::ListFull => Err(AddTaskError::ListFull),
        AddTaskOutcome::KeyReused => Err(AddTaskError::KeyReused),
    }
}
