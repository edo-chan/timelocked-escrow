mod signatures;

use sqlx::PgPool;

pub use signatures::insert_signatures;

pub async fn connect_db(db_url: &str) -> anyhow::Result<PgPool> {
    Ok(PgPool::connect(db_url).await?)
}
