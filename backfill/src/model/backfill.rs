use sqlx::PgPool;

pub async fn get_backfill_cursor(pool: &PgPool) -> anyhow::Result<Option<String>> {
    let row = sqlx::query!(
        r#"
        SELECT end_signature
        FROM backfill_state
        WHERE id = 1
        "#
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.and_then(|record| record.end_signature))
}

pub async fn set_backfill_state(
    pool: &PgPool,
    start_signature: Option<&str>,
    start_slot: Option<i64>,
    end_signature: &str,
    end_slot: i64,
) -> anyhow::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO backfill_state (id, start_signature, start_slot, end_signature, end_slot)
        VALUES (1, $1, $2, $3, $4)
        ON CONFLICT (id) DO UPDATE SET
            start_signature = COALESCE(backfill_state.start_signature, EXCLUDED.start_signature),
            start_slot = COALESCE(backfill_state.start_slot, EXCLUDED.start_slot),
            end_signature = EXCLUDED.end_signature,
            end_slot = EXCLUDED.end_slot
        "#,
        start_signature,
        start_slot,
        end_signature,
        end_slot
    )
    .execute(pool)
    .await?;
    Ok(())
}
