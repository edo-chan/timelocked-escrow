use axum::extract::{Query, State};
use axum::Json;
use common::{CreateEvent, RawEvent, WithdrawlEvent, EVENT_TYPE_CREATE, EVENT_TYPE_WITHDRAW};
use sqlx::PgPool;

use web::handlers::events::{list_events, EventsQuery};
use web::handlers::common::AppState;

#[sqlx::test(migrations = "../migrations")]
async fn list_events_returns_rows(pool: PgPool) {

    let seed = "seed-3";
    let created = RawEvent::Create(CreateEvent {
        escrow_id: "escrow-3".to_string(),
        depositor: "dep-3".to_string(),
        recipient: "rec-3".to_string(),
        amount_lamports: 3_000_000,
        unlock_time: 1_700_000_000,
        created_at: 1_700_000_000,
        slot: 20,
        signature: "sig-3".to_string(),
        timestamp: 1_700_000_000,
    });
    let withdrawn = RawEvent::Withdrawl(WithdrawlEvent {
        escrow_id: "escrow-3".to_string(),
        recipient: "rec-3".to_string(),
        amount_lamports: Some(3_000_000),
        slot: 21,
        signature: "sig-4".to_string(),
        timestamp: 1_700_000_050,
    });

    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-3",
        0i32,
        seed,
        EVENT_TYPE_CREATE,
        serde_json::to_string(&created).unwrap()
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query!(
        r#"
        INSERT INTO raw_events (signature, idx, seed, event_type, raw_data)
        VALUES ($1, $2, $3, $4, to_jsonb($5::text))
        "#,
        "sig-4",
        1i32,
        seed,
        EVENT_TYPE_WITHDRAW,
        serde_json::to_string(&withdrawn).unwrap()
    )
    .execute(&pool)
    .await
    .unwrap();

    let state = AppState { pool };
    let query = EventsQuery {
        limit: Some(10),
        cursor: None,
        event_type: None,
    };
    let Json(body) = list_events(State(state), Query(query)).await.unwrap();

    assert_eq!(body.events.len(), 2);
    assert_eq!(body.events[0].event_type, "EscrowCreated");
}
