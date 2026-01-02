use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};

use crate::parser::ParsedEvent;

pub async fn connect_db(url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new().max_connections(5).connect(url).await?;
    Ok(pool)
}

pub async fn fetch_dirty_signatures(pool: &PgPool, limit: i64) -> anyhow::Result<Vec<String>> {
    let rows = sqlx::query!(
        r#"
        SELECT signature
        FROM signatures
        WHERE dirty = TRUE
        ORDER BY signature
        LIMIT $1
        "#,
        limit
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|row| row.signature).collect())
}

pub async fn mark_signature_clean(
    tx: &mut Transaction<'_, Postgres>,
    signature: &str,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        UPDATE signatures
        SET dirty = FALSE,
            error_message = NULL
        WHERE signature = $1
        "#,
        signature
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn mark_signature_error(
    tx: &mut Transaction<'_, Postgres>,
    signature: &str,
    error_message: &str,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        UPDATE signatures
        SET dirty = FALSE,
            error_message = $2
        WHERE signature = $1
        "#,
        signature,
        error_message
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn insert_raw_event(
    tx: &mut Transaction<'_, Postgres>,
    event: &ParsedEvent,
) -> anyhow::Result<()> {
    let raw_data = serde_json::to_string(&event.raw_event)?;
    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        ON CONFLICT DO NOTHING
        "#,
        event.signature,
        event.idx as i32,
        event.seed,
        event.event_type,
        raw_data
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn insert_escrow(
    tx: &mut Transaction<'_, Postgres>,
    seed: &str,
    depositor: &str,
    recipient: &str,
    amount_lamports: i64,
    created_at: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5))
        ON CONFLICT (seed) DO NOTHING
        "#,
        seed,
        depositor,
        recipient,
        amount_lamports,
        created_at as f64
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn mark_escrow_withdrawn(
    tx: &mut Transaction<'_, Postgres>,
    seed: &str,
    withdrawn_at: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        UPDATE escrows
        SET withdrawn_at = to_timestamp($1)
        WHERE seed = $2 AND withdrawn_at IS NULL AND cancelled_at IS NULL
        "#,
        withdrawn_at as f64,
        seed
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn mark_escrow_cancelled(
    tx: &mut Transaction<'_, Postgres>,
    seed: &str,
    cancelled_at: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        UPDATE escrows
        SET cancelled_at = to_timestamp($1)
        WHERE seed = $2 AND cancelled_at IS NULL AND withdrawn_at IS NULL
        "#,
        cancelled_at as f64,
        seed
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn fetch_escrow_amount(
    tx: &mut Transaction<'_, Postgres>,
    seed: &str,
) -> anyhow::Result<Option<i64>> {
    let row = sqlx::query!(
        r#"
        SELECT amount_lamports
        FROM escrows
        WHERE seed = $1
        "#,
        seed
    )
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(|record| record.amount_lamports))
}

pub async fn update_raw_event(
    tx: &mut Transaction<'_, Postgres>,
    signature: &str,
    idx: i64,
    raw_event: &common::RawEvent,
) -> anyhow::Result<()> {
    let raw_data = serde_json::to_string(raw_event)?;
    sqlx::query!(
        r#"
        UPDATE raw_events
        SET raw_data = to_jsonb($1::text)
        WHERE signature = $2 AND idx = $3
        "#,
        raw_data,
        signature,
        idx as i32
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
