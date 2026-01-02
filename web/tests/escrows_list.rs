use axum::extract::{Query, State};
use axum::Json;
use common::{CreateEvent, RawEvent, EVENT_TYPE_CREATE};
use sqlx::PgPool;

use web::handlers::escrows_list::{list_escrows, EscrowListQuery};
use web::handlers::common::AppState;

#[sqlx::test(migrations = "../migrations")]
async fn list_escrows_returns_rows(pool: PgPool) {

    let seed = "seed-1";
    let depositor = "depositor-1";
    let recipient = "recipient-1";
    let created_at = 1_700_000_000i64;
    let unlock_time = created_at + 60;

    sqlx::query!(
        r#"
        INSERT INTO escrows (seed, depositor, recipient, amount_lamports, created_at)
        VALUES ($1, $2, $3, $4, to_timestamp($5))
        "#,
        seed,
        depositor,
        recipient,
        1_000_000i64,
        created_at as f64
    )
    .execute(&pool)
    .await
    .unwrap();

    let raw_event = RawEvent::Create(CreateEvent {
        escrow_id: "escrow-1".to_string(),
        depositor: depositor.to_string(),
        recipient: recipient.to_string(),
        amount_lamports: 1_000_000,
        unlock_time,
        created_at,
        slot: 10,
        signature: "sig-1".to_string(),
        timestamp: created_at,
    });
    let raw_data = serde_json::to_string(&raw_event).unwrap();
    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-1",
        0i32,
        seed,
        EVENT_TYPE_CREATE,
        raw_data
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let query = EscrowListQuery {
        limit: Some(10),
        cursor: None,
        status: None,
        depositor: None,
        recipient: None,
    };
    let Json(body) = list_escrows(State(state), Query(query)).await.unwrap();

    assert_eq!(body.escrows.len(), 1);
    assert_eq!(body.escrows[0].escrow_id, seed);
    assert_eq!(body.escrows[0].status, "pending");
}
