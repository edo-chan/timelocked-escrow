pub mod config;
pub mod handlers;
pub mod model;

use axum::routing::get;
use axum::Router;

pub fn build_app(pool: sqlx::PgPool) -> Router {
    Router::new()
        .route("/escrows", get(handlers::escrows_list::list_escrows))
        .route("/escrows/:id", get(handlers::escrows_get::get_escrow))
        .route("/escrows/stats", get(handlers::escrows_stats::get_stats))
        .route("/events", get(handlers::events::list_events))
        .route("/health", get(handlers::health::health))
        .with_state(handlers::common::AppState { pool })
}
