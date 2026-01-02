use solana_client::rpc_client::GetConfirmedSignaturesForAddress2Config;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use sqlx::PgPool;
use tracing::info;

use crate::model;

pub fn rpc_client(url: &str) -> RpcClient {
    RpcClient::new(url.to_string())
}

pub async fn fetch_latest(
    rpc: &RpcClient,
    pool: &PgPool,
    address: &Pubkey,
    limit: usize,
) -> anyhow::Result<()> {
    let config = GetConfirmedSignaturesForAddress2Config {
        limit: Some(limit),
        before: None,
        until: None,
        commitment: None,
    };
    let signatures = rpc.get_signatures_for_address_with_config(address, config)?;
    info!("Fetched {} latest signatures", signatures.len());
    let values = signatures.into_iter().map(|s| s.signature).collect();
    model::insert_signatures(pool, values).await?;
    Ok(())
}
