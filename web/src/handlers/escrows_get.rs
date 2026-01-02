use axum::extract::{Path, State};
use axum::Json;
use serde::Serialize;

use crate::handlers::common::{
    build_escrow_response, build_event_summary, internal_error, parse_raw_event, ApiError, AppState,
};
use crate::model::{escrows, raw_events};

#[derive(Serialize)]
pub struct EscrowDetailResponse {
    pub escrow: super::escrows_list::EscrowResponse,
    pub events: Vec<EventSummary>,
}

#[derive(Serialize)]
pub struct EventSummary {
    pub event_type: String,
    pub slot: i64,
    pub signature: String,
    pub timestamp: String,
}

pub async fn get_escrow(
    State(state): State<AppState>,
    Path(seed): Path<String>,
) -> Result<Json<EscrowDetailResponse>, ApiError> {
    let escrow = escrows::get_escrow(&state.pool, &seed)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| ApiError::not_found("escrow not found"))?;
    let events = raw_events::list_escrow_events(&state.pool, &seed)
        .await
        .map_err(internal_error)?;

    let event_responses = events
        .into_iter()
        .map(|row| parse_raw_event(&row.raw_data))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter_map(build_event_summary)
        .collect();

    Ok(Json(EscrowDetailResponse {
        escrow: build_escrow_response(&escrow),
        events: event_responses,
    }))
}
