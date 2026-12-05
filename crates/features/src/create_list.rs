//! Create a task list (FR-001 to FR-004, FR-013, FR-015).

use domain::ports::{
    Clock, CreateListOutcome, ListIdGenerator, RequestFingerprint, ResponseEncoder,
    TaskListRepository, WriteRequest,
};
use domain::{IdempotencyKey, ListTitle, StorageUnavailable, TaskList, TitleError};
use thiserror::Error;

use crate::Written;

/// Command: create a list with `title`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateList {
    /// Title as entered; trimmed and checked here.
    pub title: String,
    pub key: IdempotencyKey,
    pub fingerprint: RequestFingerprint,
}

/// Why a list was not created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CreateListError {
    #[error("invalid title: {0}")]
    InvalidTitle(#[from] TitleError),
    #[error("idempotency key reused with a different request")]
    KeyReused,
    #[error("storage unavailable")]
    StorageUnavailable,
}

impl From<StorageUnavailable> for CreateListError {
    fn from(_: StorageUnavailable) -> Self {
        Self::StorageUnavailable
    }
}

/// Creates a list, or replays the stored response for a repeated request.
///
/// # Errors
///
/// See [`CreateListError`]. Nothing is stored on error.
pub async fn create_list<R: TaskListRepository>(
    repo: &R,
    clock: &dyn Clock,
    ids: &dyn ListIdGenerator,
    encoder: &dyn ResponseEncoder<TaskList>,
    command: CreateList,
) -> Result<Written<TaskList>, CreateListError> {
    let title = ListTitle::parse(&command.title)?;
    let now = clock.now();
    let list = TaskList::create(ids.next_list_id(), title, now);
    let write = WriteRequest {
        key: command.key,
        fingerprint: command.fingerprint,
        received_at: now,
    };
    match repo.create_list(list, &write, encoder).await? {
        CreateListOutcome::Created(list) => Ok(Written::Created(list)),
        CreateListOutcome::Replayed(response) => Ok(Written::Replayed(response)),
        CreateListOutcome::KeyReused => Err(CreateListError::KeyReused),
    }
}
