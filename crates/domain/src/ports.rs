//! Ports: traits the domain needs from the outside world. Adapters implement them in the
//! `repository` and `api` crates; test versions live in `testkit`.

use std::future::Future;

use crate::errors::StorageUnavailable;
use crate::ids::{IdempotencyKey, ListId, TaskId};
use crate::task::{Task, TaskStatus, Version};
use crate::task_list::TaskList;
use crate::time::Timestamp;
use crate::title::TaskTitle;

/// Source of the current time.
pub trait Clock: Send + Sync {
    /// The current UTC time.
    fn now(&self) -> Timestamp;
}

/// Source of new list IDs: UUIDv4 from the OS random source in production (research R1).
pub trait ListIdGenerator: Send + Sync {
    /// A new, unguessable list ID.
    fn next_list_id(&self) -> ListId;
}

/// Source of new task IDs: UUIDv7 in production.
pub trait TaskIdGenerator: Send + Sync {
    /// A new task ID.
    fn next_task_id(&self) -> TaskId;
}

// ---------------------------------------------------------------------------------------------
// Task list repository (data-model.md, Ports; research R2, R3)
// ---------------------------------------------------------------------------------------------

/// What identifies "the same request" for an idempotency key: method, path, body bytes, and the
/// `If-Match` value when the request has one. The repository stores a hash of it (research R3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestFingerprint {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
    /// The raw `If-Match` header value: a status change under another version is another request.
    pub if_match: Option<String>,
}

/// Idempotency data carried by every write (FR-015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteRequest {
    pub key: IdempotencyKey,
    pub fingerprint: RequestFingerprint,
    /// When the request was received; stored with the key for expiry.
    pub received_at: Timestamp,
}

/// A successful response, stored with its idempotency key and replayed for repeats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredResponse {
    pub status: u16,
    /// JSON text of the response body.
    pub body: String,
}

/// Turns a created entity into the response stored with its idempotency key. Implemented by
/// the HTTP adapter, which owns the response format.
pub trait ResponseEncoder<T>: Send + Sync {
    /// The response for `value`.
    fn encode(&self, value: &T) -> StoredResponse;
}

/// Outcome of storing a new list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateListOutcome {
    /// Stored now.
    Created(TaskList),
    /// The key was used before with the same request: the stored response.
    Replayed(StoredResponse),
    /// The key was used before with a different request.
    KeyReused,
}

/// A task to append; the repository assigns its position under the list lock (research R2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    pub id: TaskId,
    pub title: TaskTitle,
    pub created_at: Timestamp,
}

/// Outcome of appending a task to a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddTaskOutcome {
    /// Stored now, at the end of the list.
    Created(Task),
    /// The key was used before with the same request: the stored response.
    Replayed(StoredResponse),
    /// No list has this ID (FR-012).
    NotFound,
    /// The list already holds `TaskList::MAX_TASKS` tasks (FR-023).
    ListFull,
    /// The key was used before with a different request.
    KeyReused,
}

/// A requested status change: the new status, the version the client last loaded, and when
/// the request was received (research R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusChange {
    pub status: TaskStatus,
    /// The client's `If-Match` version; the change applies only if it is still current.
    pub expected: Version,
    pub at: Timestamp,
}

/// Outcome of a status change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetTaskStatusOutcome {
    /// Stored now, with the next version.
    Changed(Task),
    /// The key was used before with the same request: the stored response.
    Replayed(StoredResponse),
    /// No task with this ID in this list.
    NotFound,
    /// The task changed since `expected`: the current task (FR-018).
    Stale(Task),
    /// The key was used before with a different request.
    KeyReused,
}

/// Storage of task lists and their tasks. Each method is one transaction; a rejected or failed
/// write stores nothing, including its idempotency key (research R3).
pub trait TaskListRepository: Send + Sync {
    /// Stores `list` (which has no tasks) under `write.key`.
    fn create_list(
        &self,
        list: TaskList,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<TaskList>,
    ) -> impl Future<Output = Result<CreateListOutcome, StorageUnavailable>> + Send;

    /// The list with all its tasks in position order, or `None`.
    fn get_list(
        &self,
        id: ListId,
    ) -> impl Future<Output = Result<Option<TaskList>, StorageUnavailable>> + Send;

    /// Appends `task` to the list `list_id` under `write.key`.
    fn add_task(
        &self,
        list_id: ListId,
        task: NewTask,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> impl Future<Output = Result<AddTaskOutcome, StorageUnavailable>> + Send;

    /// Applies `change` to the task `task_id` of the list `list_id` under `write.key`, as a
    /// compare-and-set on the version (research R4). The new version comes from
    /// [`Task::change_status`] or, without loading the task, [`Version::next`] of
    /// `change.expected`: the same rule.
    fn set_task_status(
        &self,
        list_id: ListId,
        task_id: TaskId,
        change: StatusChange,
        write: &WriteRequest,
        encoder: &dyn ResponseEncoder<Task>,
    ) -> impl Future<Output = Result<SetTaskStatusOutcome, StorageUnavailable>> + Send;
}
