use crate::handlers::{escrows_get, escrows_list, events};
use crate::model::escrows;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use common::RawEvent;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, self.message).into_response()
    }
}

pub fn build_escrow_response(row: &escrows::EscrowRow) -> escrows_list::EscrowResponse {
    let unlock_time = row
        .unlock_time
        .and_then(|value| DateTime::<Utc>::from_timestamp(value, 0).map(|dt| dt.naive_utc()))
        .unwrap_or(row.created_at);

    escrows_list::EscrowResponse {
        escrow_id: row.seed.clone(),
        depositor: row.depositor.clone(),
        recipient: row.recipient.clone(),
        amount_lamports: row.amount_lamports as u64,
        unlock_time: timestamp_to_iso(unlock_time),
        status: escrow_status(row),
        created_at: timestamp_to_iso(row.created_at),
        completed_at: escrow_completed_at(row).map(timestamp_to_iso),
    }
}

pub fn build_event_summary(raw_event: RawEvent) -> Option<escrows_get::EventSummary> {
    let slot = raw_event.slot();
    let timestamp = timestamp_from_unix(raw_event.timestamp());

    Some(escrows_get::EventSummary {
        event_type: raw_event.event_name().to_string(),
        slot,
        signature: raw_event.signature().to_string(),
        timestamp,
    })
}

pub fn build_raw_event_response(raw_event: RawEvent) -> Option<events::RawEventResponse> {
    let slot = raw_event.slot();
    let timestamp = timestamp_from_unix(raw_event.timestamp());
    let signature = raw_event.signature().to_string();

    Some(events::RawEventResponse {
        signature,
        slot,
        timestamp,
        event_type: raw_event.event_name().to_string(),
        data: raw_event.data_json(),
    })
}

pub fn parse_raw_event(raw_data: &str) -> Result<RawEvent, ApiError> {
    let value: serde_json::Value = serde_json::from_str(raw_data)
        .map_err(|err| ApiError::bad_request(format!("Invalid raw event payload: {err}")))?;

    match value {
        serde_json::Value::String(payload) => serde_json::from_str(&payload).map_err(|err| {
            ApiError::bad_request(format!("Invalid raw event payload: {err}"))
        }),
        other => serde_json::from_value(other).map_err(|err| {
            ApiError::bad_request(format!("Invalid raw event payload: {err}"))
        }),
    }
}

pub fn parse_cursor(cursor: &str) -> Option<(String, i32)> {
    let mut parts = cursor.split(':');
    let signature = parts.next()?.to_string();
    let idx = parts.next()?.parse().ok()?;
    Some((signature, idx))
}

pub fn parse_date_range(
    start: &Option<String>,
    end: &Option<String>,
) -> Result<escrows::StatsRange, ApiError> {
    let start = match start {
        Some(value) => Some(parse_date(value)?),
        None => None,
    };
    let end = match end {
        Some(value) => Some(parse_date(value)?),
        None => None,
    };

    let start_dt = start.map(|date| date.and_hms_opt(0, 0, 0).unwrap());
    let end_dt = end.map(|date| date.and_hms_opt(23, 59, 59).unwrap());

    Ok(escrows::StatsRange {
        start: start_dt,
        end: end_dt,
    })
}

fn parse_date(value: &str) -> Result<NaiveDate, ApiError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| ApiError::bad_request(format!("Invalid date: {value}")))
}

fn escrow_status(row: &escrows::EscrowRow) -> String {
    if row.cancelled_at.is_some() {
        "cancelled".to_string()
    } else if row.withdrawn_at.is_some() {
        "completed".to_string()
    } else {
        "pending".to_string()
    }
}

fn escrow_completed_at(row: &escrows::EscrowRow) -> Option<NaiveDateTime> {
    row.withdrawn_at.or(row.cancelled_at)
}

pub fn timestamp_to_iso(ts: NaiveDateTime) -> String {
    Utc.from_utc_datetime(&ts).to_rfc3339()
}

pub fn timestamp_from_unix(ts: i64) -> String {
    DateTime::<Utc>::from_timestamp(ts, 0)
        .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap())
        .to_rfc3339()
}

pub fn internal_error(err: sqlx::Error) -> ApiError {
    ApiError::internal(err.to_string())
}
