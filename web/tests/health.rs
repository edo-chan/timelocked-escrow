use axum::extract::State;
use axum::Json;
use common::{CreateEvent, RawEvent, EVENT_TYPE_CREATE};
use sqlx::PgPool;

use web::config;
use web::handlers::health::health;
use web::handlers::common::AppState;

#[sqlx::test(migrations = "../migrations")]
async fn health_reports_last_slot(pool: PgPool) {

    let raw_event = RawEvent::Create(CreateEvent {
        escrow_id: "escrow-9".to_string(),
        depositor: "dep-9".to_string(),
        recipient: "rec-9".to_string(),
        amount_lamports: 9_000_000,
        unlock_time: 1_700_000_000,
        created_at: 1_700_000_000,
        slot: 99,
        signature: "sig-9".to_string(),
        timestamp: 1_700_000_000,
    });
    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-9",
        0i32,
        "seed-9",
        EVENT_TYPE_CREATE,
        serde_json::to_string(&raw_event).unwrap()
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let Json(body) = health(State(state)).await.unwrap();

    assert_eq!(body.last_processed_slot, Some(99));
    assert_eq!(body.indexer_status, "running");
}

#[sqlx::test(migrations = "../migrations")]
async fn health_reports_stale_when_dirty(pool: PgPool) {
    let stale_cutoff = chrono::Utc::now().naive_utc()
        - chrono::Duration::seconds(config::INDEXER_STALE_SECONDS + 5);

    sqlx::query!(
        r#"
        INSERT INTO signatures (signature, dirty, created_at)
        VALUES ($1, TRUE, $2)
        "#,
        "sig-stale",
        stale_cutoff
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let Json(body) = health(State(state)).await.unwrap();

    assert_eq!(body.indexer_status, "stale");
}
