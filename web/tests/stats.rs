use axum::extract::{Query, State};
use axum::Json;
use sqlx::PgPool;

use web::handlers::escrows_stats::{get_stats, StatsQuery};
use web::handlers::common::AppState;

#[sqlx::test(migrations = "../migrations")]
async fn stats_summarize_escrows(pool: PgPool) {

    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at, withdrawn_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5), to_timestamp($6))
        "#,
        "seed-complete",
        "dep-a",
        "rec-a",
        5_000_000i64,
        1_700_000_000i64 as f64,
        1_700_000_500i64 as f64
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at, cancelled_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5), to_timestamp($6))
        "#,
        "seed-cancel",
        "dep-b",
        "rec-b",
        2_000_000i64,
        1_700_000_100i64 as f64,
        1_700_000_200i64 as f64
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5))
        "#,
        "seed-pending",
        "dep-c",
        "rec-c",
        3_000_000i64,
        1_700_000_300i64 as f64
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let query = StatsQuery {
        start_date: Some("2023-11-14".to_string()),
        end_date: Some("2023-12-31".to_string()),
    };
    let Json(body) = get_stats(State(state), Query(query)).await.unwrap();

    assert_eq!(body.total_escrows, 3);
    assert_eq!(body.by_status.completed, 1);
    assert_eq!(body.by_status.cancelled, 1);
    assert_eq!(body.by_status.pending, 1);
}
