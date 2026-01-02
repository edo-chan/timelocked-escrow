use chrono::{Duration, Utc};
use sqlx::postgres::PgPool;

pub async fn has_stale_dirty_signatures(
    pool: &PgPool,
    stale_after_seconds: i64,
) -> sqlx::Result<bool> {
    let cutoff = Utc::now().naive_utc() - Duration::seconds(stale_after_seconds);
    let row = sqlx::query!(
        r#"
        SELECT EXISTS(
            SELECT 1
            FROM signatures
            WHERE dirty = TRUE
              AND created_at < $1
        ) as "has_stale!"
        "#,
        cutoff
    )
    .fetch_one(pool)
    .await?;
    Ok(row.has_stale)
}
