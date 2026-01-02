use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::handlers::common::{build_escrow_response, internal_error, ApiError, AppState};
use crate::model::escrows;

#[derive(Deserialize)]
pub struct EscrowListQuery {
    pub limit: Option<u32>,
    pub cursor: Option<String>,
    pub status: Option<String>,
    pub depositor: Option<String>,
    pub recipient: Option<String>,
}

#[derive(Serialize)]
pub struct EscrowResponse {
    pub escrow_id: String,
    pub depositor: String,
    pub recipient: String,
    pub amount_lamports: u64,
    pub unlock_time: String,
    pub status: String,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Serialize)]
pub struct EscrowListResponse {
    pub escrows: Vec<EscrowResponse>,
    pub next_cursor: Option<String>,
}

pub async fn list_escrows(
    State(state): State<AppState>,
    Query(params): Query<EscrowListQuery>,
) -> Result<Json<EscrowListResponse>, ApiError> {
    let limit = params.limit.unwrap_or(50).min(200) as i64;
    let rows = escrows::list_escrows(
        &state.pool,
        escrows::EscrowFilter {
            limit,
            cursor: params.cursor.clone(),
            status: params.status.clone(),
            depositor: params.depositor.clone(),
            recipient: params.recipient.clone(),
        },
    )
    .await
    .map_err(internal_error)?;

    let escrows: Vec<_> = rows.iter().map(build_escrow_response).collect();
    let next_cursor = rows.last().map(|row| row.seed.clone());
    Ok(Json(EscrowListResponse {
        escrows,
        next_cursor,
    }))
}
