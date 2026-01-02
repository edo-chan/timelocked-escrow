use axum::extract::State;
use axum::Json;
use serde::Serialize;

use crate::config;
use crate::handlers::common::{internal_error, ApiError, AppState};
use crate::model::{raw_events, signatures};

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub indexer_status: String,
    pub last_processed_slot: Option<i64>,
    pub program_id: String,
}

pub async fn health(State(state): State<AppState>) -> Result<Json<HealthResponse>, ApiError> {
    let last_slot = raw_events::last_processed_slot(&state.pool)
        .await
        .map_err(internal_error)?;
    let has_stale_dirty = signatures::has_stale_dirty_signatures(
        &state.pool,
        config::INDEXER_STALE_SECONDS,
    )
    .await
    .map_err(internal_error)?;
    let indexer_status = if has_stale_dirty {
        "stale"
    } else {
        "running"
    };
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        indexer_status: indexer_status.to_string(),
        last_processed_slot: last_slot,
        program_id: config::PROGRAM_ID.to_string(),
    }))
}
