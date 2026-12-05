//! `POST /api/v1/lists/{listId}/tasks` (FR-005 to FR-008, FR-012, FR-013, FR-015, FR-016,
//! FR-023) and `PUT /api/v1/lists/{listId}/tasks/{taskId}/status` (FR-017 to FR-020).

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use domain::ports::ResponseEncoder;
use domain::{ListId, TaskId};
use features::Written;
use features::add_task::{AddTask, AddTaskError, add_task};
use features::set_task_status::{SetTaskStatus, SetTaskStatusError, set_task_status};
use serde_json::Value;

use crate::app::AppState;
use crate::dto::{
    ChangedTaskEncoder, CreatedTaskEncoder, StatusRequest, TaskDto, TitleRequest, task_location,
};
use crate::extract::{PathIds, Write, if_match_version};
use crate::problem::Problem;
use crate::problem_types;
use crate::routes::{json_response, malformed_id, replay, title_problem};

pub async fn add(
    State(state): State<AppState>,
    PathIds(list_id): PathIds<String>,
    write: Write<TitleRequest>,
) -> Response {
    let Ok(list_id) = ListId::parse(&list_id) else {
        return malformed_id("listId").into_response();
    };
    let command = AddTask {
        list_id,
        title: write.body.title,
        key: write.key,
        fingerprint: write.fingerprint,
    };
    let result = add_task(
        &state.task_lists,
        state.clock.as_ref(),
        state.task_ids.as_ref(),
        &CreatedTaskEncoder,
        command,
    )
    .await;
    match result {
        Ok(Written::Created(task)) => {
            let location = task_location(&list_id.to_string(), &task.id().to_string());
            json_response(
                StatusCode::CREATED,
                CreatedTaskEncoder.encode(&task).body,
                Some(location),
            )
        }
        Ok(Written::Replayed(stored)) => replay(stored, |ids| {
            task_location(ids.list_id.as_deref().unwrap_or_default(), &ids.id)
        }),
        Err(AddTaskError::InvalidTitle(error)) => title_problem(error).into_response(),
        Err(AddTaskError::ListNotFound) => {
            Problem::new(&problem_types::LIST_NOT_FOUND).into_response()
        }
        Err(AddTaskError::ListFull) => Problem::new(&problem_types::LIST_FULL).into_response(),
        Err(AddTaskError::KeyReused) => {
            Problem::new(&problem_types::IDEMPOTENCY_KEY_REUSED).into_response()
        }
        Err(AddTaskError::StorageUnavailable) => Problem::storage_unavailable().into_response(),
    }
}

pub async fn set_status(
    State(state): State<AppState>,
    PathIds((list_id, task_id)): PathIds<(String, String)>,
    headers: HeaderMap,
    write: Write<StatusRequest>,
) -> Response {
    let Ok(list_id) = ListId::parse(&list_id) else {
        return malformed_id("listId").into_response();
    };
    let Ok(task_id) = TaskId::parse(&task_id) else {
        return malformed_id("taskId").into_response();
    };
    let expected = match if_match_version(&headers) {
        Ok(version) => version,
        Err(problem) => return problem.into_response(),
    };
    let command = SetTaskStatus {
        list_id,
        task_id,
        status: write.body.status.into(),
        expected,
        key: write.key,
        fingerprint: write.fingerprint,
    };
    let result = set_task_status(
        &state.task_lists,
        state.clock.as_ref(),
        &ChangedTaskEncoder,
        command,
    )
    .await;
    match result {
        Ok(Written::Created(task)) => {
            json_response(StatusCode::OK, ChangedTaskEncoder.encode(&task).body, None)
        }
        Ok(Written::Replayed(stored)) => json_response(
            StatusCode::from_u16(stored.status).unwrap_or(StatusCode::OK),
            stored.body,
            None,
        ),
        Err(SetTaskStatusError::Stale(current)) => {
            let current = serde_json::to_value(TaskDto::from(&current)).unwrap_or(Value::Null);
            Problem::new(&problem_types::TASK_CHANGED)
                .with_extension("currentTask", current)
                .into_response()
        }
        Err(SetTaskStatusError::TaskNotFound) => {
            Problem::new(&problem_types::TASK_NOT_FOUND).into_response()
        }
        Err(SetTaskStatusError::KeyReused) => {
            Problem::new(&problem_types::IDEMPOTENCY_KEY_REUSED).into_response()
        }
        Err(SetTaskStatusError::StorageUnavailable) => {
            Problem::storage_unavailable().into_response()
        }
    }
}
