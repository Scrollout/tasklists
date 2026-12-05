//! `/health/live` and `/health/ready` (Principle VIII).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::app::AppState;

/// The process is running; no dependency is checked.
pub async fn live() -> Response {
    Json(json!({ "status": "ok" })).into_response()
}

/// Ready to serve: the database answers within the acquire timeout.
pub async fn ready(State(state): State<AppState>) -> Response {
    if state.db.ping().await {
        Json(json!({ "status": "ok" })).into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unavailable" })),
        )
            .into_response()
    }
}
