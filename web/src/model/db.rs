use sqlx::postgres::{PgPool, PgPoolOptions};

pub async fn connect_db(url: &str) -> sqlx::Result<PgPool> {
    let pool = PgPoolOptions::new().max_connections(5).connect(url).await?;
    Ok(pool)
}
