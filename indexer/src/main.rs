mod config;
mod model;
mod parser;
mod service;

use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let pool = model::connect_db(config::DB_URL).await?;
    let rpc = service::rpc_client(config::RPC_URL);
    loop {
        info!("Processing pending signatures");
        service::process_pending(&rpc, &pool).await?;
        tokio::time::sleep(std::time::Duration::from_secs(config::POLL_INTERVAL_SECS)).await;
    }
}
