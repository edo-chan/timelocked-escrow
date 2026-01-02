use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::handlers::common::{
    build_raw_event_response, internal_error, parse_cursor, parse_raw_event, ApiError, AppState,
};
use crate::model::raw_events;

#[derive(Deserialize)]
pub struct EventsQuery {
    pub limit: Option<u32>,
    pub cursor: Option<String>,
    pub event_type: Option<u32>,
}

#[derive(Serialize)]
pub struct EventsResponse {
    pub events: Vec<RawEventResponse>,
    pub next_cursor: Option<String>,
}

#[derive(Serialize)]
pub struct RawEventResponse {
    pub signature: String,
    pub slot: i64,
    pub timestamp: String,
    pub event_type: String,
    pub data: Value,
}

pub async fn list_events(
    State(state): State<AppState>,
    Query(params): Query<EventsQuery>,
) -> Result<Json<EventsResponse>, ApiError> {
    let limit = params.limit.unwrap_or(50).min(200) as i64;
    let cursor = params.cursor.as_deref().and_then(parse_cursor);
    let event_type = params.event_type.map(|value| value as i32);

    let rows = raw_events::list_events(
        &state.pool,
        raw_events::EventsFilter {
            limit,
            cursor,
            event_type,
        },
    )
    .await
    .map_err(internal_error)?;

    let mut events = Vec::new();
    let mut next_cursor = None;
    for row in rows {
        let raw_event = parse_raw_event(&row.raw_data)?;
        if let Some(event) = build_raw_event_response(raw_event) {
            next_cursor = Some(format!("{}:{}", row.signature, row.idx));
            events.push(event);
        }
    }

    Ok(Json(EventsResponse {
        events,
        next_cursor,
    }))
}
