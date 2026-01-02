use axum::extract::{Path, State};
use axum::Json;
use common::{CancelEvent, CreateEvent, RawEvent, EVENT_TYPE_CANCEL, EVENT_TYPE_CREATE};
use sqlx::PgPool;

use web::handlers::escrows_get::get_escrow;
use web::handlers::common::AppState;

#[sqlx::test(migrations = "../migrations")]
async fn get_escrow_returns_events(pool: PgPool) {

    let seed = "seed-2";
    let depositor = "depositor-2";
    let recipient = "recipient-2";
    let created_at = 1_700_000_100i64;

    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5))
        "#,
        seed,
        depositor,
        recipient,
        2_000_000i64,
        created_at as f64
    )
    .execute(&pool)
    .await
    .unwrap();

    let create_event = RawEvent::Create(CreateEvent {
        escrow_id: "escrow-2".to_string(),
        depositor: depositor.to_string(),
        recipient: recipient.to_string(),
        amount_lamports: 2_000_000,
        unlock_time: created_at + 100,
        created_at,
        slot: 11,
        signature: "sig-create".to_string(),
        timestamp: created_at,
    });
    let cancel_event = RawEvent::Cancel(CancelEvent {
        escrow_id: "escrow-2".to_string(),
        depositor: depositor.to_string(),
        amount_lamports: Some(2_000_000),
        slot: 12,
        signature: "sig-cancel".to_string(),
        timestamp: created_at + 50,
    });

    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-create",
        0i32,
        seed,
        EVENT_TYPE_CREATE,
        serde_json::to_string(&create_event).unwrap()
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-cancel",
        1i32,
        seed,
        EVENT_TYPE_CANCEL,
        serde_json::to_string(&cancel_event).unwrap()
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let Json(body) = get_escrow(State(state), Path(seed.to_string()))
        .await
        .unwrap();

    assert_eq!(body.escrow.escrow_id, seed);
    assert_eq!(body.events.len(), 2);
    assert_eq!(body.events[0].event_type, "EscrowCreated");
}
