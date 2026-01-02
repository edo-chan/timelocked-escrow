use listener::{config, model, service};
use tracing::{error, info};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let pool = model::connect_db(config::DB_URL).await?;
    let rpc = service::rpc_client(config::RPC_URL);
    let program = config::program_pubkey()?;

    loop {
        info!("Polling latest signatures");
        if let Err(err) = service::fetch_latest(&rpc, &pool, &program, config::LATEST_LIMIT).await {
            error!("Failed to fetch signatures: {err}");
        }
        tokio::time::sleep(std::time::Duration::from_secs(config::POLL_INTERVAL_SECS)).await;
    }
}
