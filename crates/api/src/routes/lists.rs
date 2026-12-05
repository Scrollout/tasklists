//! `POST /api/v1/lists` and `GET /api/v1/lists/{listId}` (FR-001 to FR-004, FR-009 to FR-015).

use std::fmt::Write as _;

use axum::extract::State;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use domain::ListId;
use domain::ports::ResponseEncoder;
use features::Written;
use features::create_list::{CreateList, CreateListError, create_list};
use features::get_list::{GetListError, get_list};
use sha2::{Digest, Sha256};

use crate::app::AppState;
use crate::dto::{CreatedListEncoder, TaskListDto, TitleRequest, list_location, to_json};
use crate::extract::{PathIds, Write};
use crate::problem::Problem;
use crate::problem_types;
use crate::routes::{json_response, malformed_id, replay, title_problem};

/// Bytes of the body hash used in the `ETag`.
const ETAG_HASH_BYTES: usize = 16;

pub async fn create(State(state): State<AppState>, write: Write<TitleRequest>) -> Response {
    let command = CreateList {
        title: write.body.title,
        key: write.key,
        fingerprint: write.fingerprint,
    };
    let result = create_list(
        &state.task_lists,
        state.clock.as_ref(),
        state.list_ids.as_ref(),
        &CreatedListEncoder,
        command,
    )
    .await;
    match result {
        Ok(Written::Created(list)) => {
            let stored = CreatedListEncoder.encode(&list);
            json_response(
                StatusCode::CREATED,
                stored.body,
                Some(list_location(&list.id().to_string())),
            )
        }
        Ok(Written::Replayed(stored)) => replay(stored, |ids| list_location(&ids.id)),
        Err(CreateListError::InvalidTitle(error)) => title_problem(error).into_response(),
        Err(CreateListError::KeyReused) => {
            Problem::new(&problem_types::IDEMPOTENCY_KEY_REUSED).into_response()
        }
        Err(CreateListError::StorageUnavailable) => Problem::storage_unavailable().into_response(),
    }
}

pub async fn get(State(state): State<AppState>, PathIds(list_id): PathIds<String>) -> Response {
    let Ok(list_id) = ListId::parse(&list_id) else {
        return malformed_id("listId").into_response();
    };
    match get_list(&state.task_lists, list_id).await {
        Ok(list) => {
            let body = to_json(&TaskListDto::from(&list));
            let etag = strong_etag(&body);
            let mut response = json_response(StatusCode::OK, body, None);
            if let Ok(value) = HeaderValue::from_str(&etag) {
                response.headers_mut().insert(header::ETAG, value);
            }
            response
        }
        Err(GetListError::ListNotFound) => {
            Problem::new(&problem_types::LIST_NOT_FOUND).into_response()
        }
        Err(GetListError::StorageUnavailable) => Problem::storage_unavailable().into_response(),
    }
}

/// Strong entity tag over the response body (research R7).
fn strong_etag(body: &str) -> String {
    let digest = Sha256::digest(body.as_bytes());
    let mut etag = String::from("\"");
    for byte in &digest[..ETAG_HASH_BYTES] {
        let _ = write!(etag, "{byte:02x}");
    }
    etag.push('"');
    etag
}
