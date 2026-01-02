use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::handlers::common::{internal_error, parse_date_range, ApiError, AppState};
use crate::model::escrows;

#[derive(Deserialize)]
pub struct StatsQuery {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Serialize)]
pub struct StatsResponse {
    pub total_escrows: u64,
    pub total_volume_lamports: u64,
    pub by_status: StatusCounts,
    pub daily_created: Vec<DailyStat>,
}

#[derive(Serialize)]
pub struct StatusCounts {
    pub pending: u64,
    pub completed: u64,
    pub cancelled: u64,
}

#[derive(Serialize)]
pub struct DailyStat {
    pub date: String,
    pub count: u64,
    pub volume_lamports: u64,
}

pub async fn get_stats(
    State(state): State<AppState>,
    Query(params): Query<StatsQuery>,
) -> Result<Json<StatsResponse>, ApiError> {
    let range = parse_date_range(&params.start_date, &params.end_date)?;

    let totals = escrows::stats_totals(&state.pool, &range)
        .await
        .map_err(internal_error)?;
    let status = escrows::stats_by_status(&state.pool, &range)
        .await
        .map_err(internal_error)?;
    let daily = escrows::stats_daily(&state.pool, &range)
        .await
        .map_err(internal_error)?;

    Ok(Json(StatsResponse {
        total_escrows: totals.total as u64,
        total_volume_lamports: totals.volume as u64,
        by_status: StatusCounts {
            pending: status.pending as u64,
            completed: status.completed as u64,
            cancelled: status.cancelled as u64,
        },
        daily_created: daily
            .into_iter()
            .map(|row| DailyStat {
                date: row.date.to_string(),
                count: row.count as u64,
                volume_lamports: row.volume as u64,
            })
            .collect(),
    }))
}
