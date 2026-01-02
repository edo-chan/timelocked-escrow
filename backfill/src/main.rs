mod config;
mod model;
mod service;

use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let pool = model::connect_db(config::DB_URL).await?;
    let rpc = service::rpc_client(config::RPC_URL);
    let program = config::program_pubkey()?;

    info!("Starting backfill");
    service::backfill(&rpc, &pool, &program).await?;
    info!("Backfill completed");
    Ok(())
}
