mod backfill;
mod signatures;

use sqlx::PgPool;

pub use backfill::{get_backfill_cursor, set_backfill_state};
pub use signatures::insert_signatures;

pub async fn connect_db(db_url: &str) -> anyhow::Result<PgPool> {
    Ok(PgPool::connect(db_url).await?)
}
