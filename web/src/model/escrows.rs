use chrono::{NaiveDate, NaiveDateTime};
use sqlx::postgres::PgPool;
use sqlx::FromRow;

#[derive(Clone)]
pub struct EscrowFilter {
    pub limit: i64,
    pub cursor: Option<String>,
    pub status: Option<String>,
    pub depositor: Option<String>,
    pub recipient: Option<String>,
}

#[derive(Clone)]
pub struct StatsRange {
    pub start: Option<NaiveDateTime>,
    pub end: Option<NaiveDateTime>,
}

#[derive(FromRow, Clone)]
pub struct EscrowRow {
    pub seed: String,
    pub depositor: String,
    pub recipient: String,
    pub amount_lamports: i64,
    pub created_at: NaiveDateTime,
    pub cancelled_at: Option<NaiveDateTime>,
    pub withdrawn_at: Option<NaiveDateTime>,
    pub unlock_time: Option<i64>,
}

#[derive(Clone)]
pub struct StatsTotals {
    pub total: i64,
    pub volume: i64,
}

#[derive(Clone)]
pub struct StatusCounts {
    pub pending: i64,
    pub completed: i64,
    pub cancelled: i64,
}

#[derive(Clone)]
pub struct DailyRow {
    pub date: NaiveDate,
    pub count: i64,
    pub volume: i64,
}

pub async fn list_escrows(pool: &PgPool, filter: EscrowFilter) -> sqlx::Result<Vec<EscrowRow>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            e.seed,
            e.depositor,
            e.recipient,
            e.amount_lamports,
            e.created_at,
            e.cancelled_at,
            e.withdrawn_at,
            NULLIF(
                COALESCE(
                    r.raw_data->'data'->>'unlock_time',
                    (r.raw_data#>>'{}')::jsonb->'data'->>'unlock_time'
                ),
                ''
            )::BIGINT as "unlock_time?"
        FROM escrows e
        LEFT JOIN raw_events r ON e.seed = r.seed AND r.event_type = 0
        WHERE ($1::text IS NULL OR e.seed > $1)
          AND ($2::text IS NULL OR e.depositor = $2)
          AND ($3::text IS NULL OR e.recipient = $3)
          AND (
            $4::text IS NULL
            OR ($4 = 'pending' AND e.cancelled_at IS NULL AND e.withdrawn_at IS NULL)
            OR ($4 = 'completed' AND e.withdrawn_at IS NOT NULL)
            OR ($4 = 'cancelled' AND e.cancelled_at IS NOT NULL)
          )
        ORDER BY e.seed ASC
        LIMIT $5
        "#,
        filter.cursor,
        filter.depositor,
        filter.recipient,
        filter.status,
        filter.limit
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| EscrowRow {
            seed: row.seed,
            depositor: row.depositor,
            recipient: row.recipient,
            amount_lamports: row.amount_lamports,
            created_at: row.created_at,
            cancelled_at: row.cancelled_at,
            withdrawn_at: row.withdrawn_at,
            unlock_time: row.unlock_time,
        })
        .collect())
}

pub async fn get_escrow(pool: &PgPool, seed: &str) -> sqlx::Result<Option<EscrowRow>> {
    let row = sqlx::query!(
        r#"
        SELECT
            e.seed,
            e.depositor,
            e.recipient,
            e.amount_lamports,
            e.created_at,
            e.cancelled_at,
            e.withdrawn_at,
            NULLIF(
                COALESCE(
                    r.raw_data->'data'->>'unlock_time',
                    (r.raw_data#>>'{}')::jsonb->'data'->>'unlock_time'
                ),
                ''
            )::BIGINT as "unlock_time?"
        FROM escrows e
        LEFT JOIN raw_events r ON e.seed = r.seed AND r.event_type = 0
        WHERE e.seed = $1
        "#,
        seed
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|row| EscrowRow {
        seed: row.seed,
        depositor: row.depositor,
        recipient: row.recipient,
        amount_lamports: row.amount_lamports,
        created_at: row.created_at,
        cancelled_at: row.cancelled_at,
        withdrawn_at: row.withdrawn_at,
        unlock_time: row.unlock_time,
    }))
}

pub async fn stats_totals(pool: &PgPool, range: &StatsRange) -> sqlx::Result<StatsTotals> {
    let row = sqlx::query!(
        r#"
        SELECT COUNT(*) as total, COALESCE(SUM(amount_lamports), 0)::BIGINT as volume
        FROM escrows
        WHERE ($1::timestamp IS NULL OR created_at >= $1)
          AND ($2::timestamp IS NULL OR created_at <= $2)
        "#,
        range.start,
        range.end
    )
    .fetch_one(pool)
    .await?;
    Ok(StatsTotals {
        total: row.total.unwrap_or(0),
        volume: row.volume.unwrap_or(0),
    })
}

pub async fn stats_by_status(pool: &PgPool, range: &StatsRange) -> sqlx::Result<StatusCounts> {
    let pending = sqlx::query!(
        r#"
        SELECT COUNT(*) as count
        FROM escrows
        WHERE ($1::timestamp IS NULL OR created_at >= $1)
          AND ($2::timestamp IS NULL OR created_at <= $2)
          AND cancelled_at IS NULL
          AND withdrawn_at IS NULL
        "#,
        range.start,
        range.end
    )
    .fetch_one(pool)
    .await?;

    let completed = sqlx::query!(
        r#"
        SELECT COUNT(*) as count
        FROM escrows
        WHERE ($1::timestamp IS NULL OR created_at >= $1)
          AND ($2::timestamp IS NULL OR created_at <= $2)
          AND withdrawn_at IS NOT NULL
        "#,
        range.start,
        range.end
    )
    .fetch_one(pool)
    .await?;

    let cancelled = sqlx::query!(
        r#"
        SELECT COUNT(*) as count
        FROM escrows
        WHERE ($1::timestamp IS NULL OR created_at >= $1)
          AND ($2::timestamp IS NULL OR created_at <= $2)
          AND cancelled_at IS NOT NULL
        "#,
        range.start,
        range.end
    )
    .fetch_one(pool)
    .await?;

    Ok(StatusCounts {
        pending: pending.count.unwrap_or(0),
        completed: completed.count.unwrap_or(0),
        cancelled: cancelled.count.unwrap_or(0),
    })
}

pub async fn stats_daily(pool: &PgPool, range: &StatsRange) -> sqlx::Result<Vec<DailyRow>> {
    let rows = sqlx::query!(
        r#"
        SELECT DATE(created_at) as day,
               COUNT(*) as count,
               COALESCE(SUM(amount_lamports), 0)::BIGINT as volume
        FROM escrows
        WHERE ($1::timestamp IS NULL OR created_at >= $1)
          AND ($2::timestamp IS NULL OR created_at <= $2)
        GROUP BY day
        ORDER BY day
        "#,
        range.start,
        range.end
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .filter_map(|row| {
            Some(DailyRow {
                date: row.day?,
                count: row.count.unwrap_or(0),
                volume: row.volume.unwrap_or(0),
            })
        })
        .collect())
}
