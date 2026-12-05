//! `POST /api/v1/lists/{listId}/tasks` (FR-005 to FR-008, FR-012, FR-013, FR-015, FR-016,
//! FR-023).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use domain::ListId;
use domain::ports::ResponseEncoder;
use features::Written;
use features::add_task::{AddTask, AddTaskError, add_task};

use crate::app::AppState;
use crate::dto::{CreatedTaskEncoder, TitleRequest, task_location};
use crate::extract::Write;
use crate::problem::Problem;
use crate::problem_types;
use crate::routes::{json_response, malformed_id, replay, title_problem};

pub async fn add(
    State(state): State<AppState>,
    Path(list_id): Path<String>,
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
