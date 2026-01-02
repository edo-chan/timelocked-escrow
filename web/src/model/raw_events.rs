use sqlx::postgres::PgPool;
use sqlx::FromRow;

#[derive(Clone)]
pub struct EventsFilter {
    pub limit: i64,
    pub cursor: Option<(String, i32)>,
    pub event_type: Option<i32>,
}

#[derive(FromRow, Clone)]
pub struct EventRow {
    pub signature: String,
    pub idx: i32,
    pub raw_data: String,
}

pub async fn list_escrow_events(pool: &PgPool, seed: &str) -> sqlx::Result<Vec<EventRow>> {
    let rows = sqlx::query!(
        r#"
        SELECT signature, idx, raw_data::text as "raw_data!"
        FROM raw_events
        WHERE seed = $1
        ORDER BY signature ASC, idx ASC
        "#,
        seed
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| EventRow {
            signature: row.signature,
            idx: row.idx,
            raw_data: row.raw_data,
        })
        .collect())
}

pub async fn list_events(pool: &PgPool, filter: EventsFilter) -> sqlx::Result<Vec<EventRow>> {
    let (cursor_sig, cursor_idx) = filter
        .cursor
        .as_ref()
        .map(|(sig, idx)| (Some(sig.clone()), Some(*idx)))
        .unwrap_or((None, None));

    let rows = if cursor_sig.is_some() {
        sqlx::query_as!(
            EventRow,
            r#"
            SELECT signature, idx, COALESCE(raw_data::text, '') as "raw_data!"
            FROM raw_events
            WHERE ($1::int4 IS NULL OR event_type = $1)
              AND (
                signature > $2 OR (signature = $2 AND idx > COALESCE($3, 0))
              )
            ORDER BY signature ASC, idx ASC
            LIMIT $4
            "#,
            filter.event_type,
            cursor_sig,
            cursor_idx,
            filter.limit
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            EventRow,
            r#"
            SELECT signature, idx, COALESCE(raw_data::text, '') as "raw_data!"
            FROM raw_events
            WHERE ($1::int4 IS NULL OR event_type = $1)
            ORDER BY signature ASC, idx ASC
            LIMIT $2
            "#,
            filter.event_type,
            filter.limit
        )
        .fetch_all(pool)
        .await?
    };

    Ok(rows)
}

pub async fn last_processed_slot(pool: &PgPool) -> sqlx::Result<Option<i64>> {
    let row = sqlx::query!(
        r#"
        SELECT MAX(
            COALESCE(
                (raw_data->'data'->>'slot')::BIGINT,
                ((raw_data#>>'{}')::jsonb->'data'->>'slot')::BIGINT
            )
        ) as slot
        FROM raw_events
        "#
    )
    .fetch_one(pool)
    .await?;
    Ok(row.slot)
}
