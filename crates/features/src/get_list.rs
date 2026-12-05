//! Get a list with all its tasks (FR-009 to FR-012, FR-014).

use domain::ports::TaskListRepository;
use domain::{ListId, StorageUnavailable, TaskList};
use thiserror::Error;

/// Why a list could not be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum GetListError {
    #[error("list not found")]
    ListNotFound,
    #[error("storage unavailable")]
    StorageUnavailable,
}

impl From<StorageUnavailable> for GetListError {
    fn from(_: StorageUnavailable) -> Self {
        Self::StorageUnavailable
    }
}

/// The list `id` with its tasks in position order.
///
/// # Errors
///
/// See [`GetListError`].
pub async fn get_list<R: TaskListRepository>(
    repo: &R,
    id: ListId,
) -> Result<TaskList, GetListError> {
    repo.get_list(id).await?.ok_or(GetListError::ListNotFound)
}
