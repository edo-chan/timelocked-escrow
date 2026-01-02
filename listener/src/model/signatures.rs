use sqlx::PgPool;

pub async fn insert_signatures(pool: &PgPool, signatures: Vec<String>) -> anyhow::Result<()> {
    for signature in signatures {
        sqlx::query!(
            r#"
            INSERT INTO signatures (signature, dirty)
            VALUES ($1, $2)
            ON CONFLICT (signature) DO NOTHING
            "#,
            signature,
            true
        )
        .execute(pool)
        .await?;
    }
    Ok(())
}
