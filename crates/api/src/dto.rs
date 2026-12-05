//! JSON shapes of the API (`openapi/openapi.yaml`) and the response encoders stored with
//! idempotency keys.

use axum::http::StatusCode;
use domain::ports::{ResponseEncoder, StoredResponse};
use domain::{Task, TaskList, TaskStatus, Timestamp};
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;

/// `CreateListRequest` and `AddTaskRequest`: unknown fields are rejected.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TitleRequest {
    pub title: String,
}

/// `TaskStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StatusDto {
    Open,
    Done,
}

impl From<StatusDto> for TaskStatus {
    fn from(status: StatusDto) -> Self {
        match status {
            StatusDto::Open => Self::Open,
            StatusDto::Done => Self::Done,
        }
    }
}

/// `SetTaskStatusRequest`: unknown fields are rejected.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusRequest {
    pub status: StatusDto,
}

/// `Task`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskDto {
    pub id: String,
    pub list_id: String,
    pub title: String,
    pub position: usize,
    pub status: String,
    pub version: u32,
}

/// `TaskList`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskListDto {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub tasks: Vec<TaskDto>,
}

impl From<&Task> for TaskDto {
    fn from(task: &Task) -> Self {
        Self {
            id: task.id().to_string(),
            list_id: task.list_id().to_string(),
            title: task.title().as_str().to_owned(),
            position: task.position().get(),
            status: task.status().as_str().to_owned(),
            version: task.version().get(),
        }
    }
}

impl From<&TaskList> for TaskListDto {
    fn from(list: &TaskList) -> Self {
        Self {
            id: list.id().to_string(),
            title: list.title().as_str().to_owned(),
            created_at: rfc3339(list.created_at()),
            tasks: list.tasks().iter().map(TaskDto::from).collect(),
        }
    }
}

/// RFC 3339 in UTC (`…Z`).
#[must_use]
pub fn rfc3339(at: Timestamp) -> String {
    at.as_offset_date_time()
        .format(&Rfc3339)
        .unwrap_or_else(|_| at.as_offset_date_time().unix_timestamp().to_string())
}

/// JSON text of `value`.
///
/// # Panics
///
/// If `value` fails to serialize. The response DTOs hold only strings, numbers, and sequences,
/// so this is a programming error; it must fail loudly instead of storing an empty body that a
/// replay would return.
#[must_use]
#[allow(clippy::expect_used)]
pub fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("response DTOs serialize")
}

/// Encodes a created list as its `201` response.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreatedListEncoder;

impl ResponseEncoder<TaskList> for CreatedListEncoder {
    fn encode(&self, list: &TaskList) -> StoredResponse {
        StoredResponse {
            status: StatusCode::CREATED.as_u16(),
            body: to_json(&TaskListDto::from(list)),
        }
    }
}

/// Encodes a created task as its `201` response.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreatedTaskEncoder;

impl ResponseEncoder<Task> for CreatedTaskEncoder {
    fn encode(&self, task: &Task) -> StoredResponse {
        StoredResponse {
            status: StatusCode::CREATED.as_u16(),
            body: to_json(&TaskDto::from(task)),
        }
    }
}

/// Encodes a changed task as its `200` response.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChangedTaskEncoder;

impl ResponseEncoder<Task> for ChangedTaskEncoder {
    fn encode(&self, task: &Task) -> StoredResponse {
        StoredResponse {
            status: StatusCode::OK.as_u16(),
            body: to_json(&TaskDto::from(task)),
        }
    }
}

/// `Location` of a list resource.
#[must_use]
pub fn list_location(id: &str) -> String {
    format!("/api/v1/lists/{id}")
}

/// `Location` of a task's status resource.
#[must_use]
pub fn task_location(list_id: &str, task_id: &str) -> String {
    format!("/api/v1/lists/{list_id}/tasks/{task_id}/status")
}

/// IDs read back from a stored list response, for its `Location` on replay.
#[derive(Debug, Deserialize)]
pub struct StoredIds {
    pub id: String,
    #[serde(rename = "listId")]
    pub list_id: Option<String>,
}
