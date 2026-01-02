use solana_client::rpc_client::GetConfirmedSignaturesForAddress2Config;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signature;
use sqlx::PgPool;
use tracing::info;

use crate::model;

pub fn rpc_client(url: &str) -> RpcClient {
    RpcClient::new(url.to_string())
}

pub async fn backfill(rpc: &RpcClient, pool: &PgPool, address: &Pubkey) -> anyhow::Result<()> {
    let mut before = model::get_backfill_cursor(pool)
        .await?
        .and_then(|sig| sig.parse().ok());
    loop {
        let config = GetConfirmedSignaturesForAddress2Config {
            limit: Some(1000),
            before,
            until: None,
            commitment: None,
        };
        let signatures = rpc.get_signatures_for_address_with_config(address, config)?;
        if signatures.is_empty() {
            info!("Backfill reached oldest signature, stopping.");
            break;
        }
        if let Some(oldest) = signatures.last() {
            info!("Backfill fetched {} signatures", signatures.len());
            let (start_signature, start_slot) = match signatures.first() {
                Some(sig) => (Some(sig.signature.as_str()), Some(sig.slot as i64)),
                None => (None, None),
            };
            model::set_backfill_state(
                pool,
                start_signature,
                start_slot,
                &oldest.signature,
                oldest.slot as i64,
            )
            .await?;
            before = oldest.signature.parse::<Signature>().ok();
        }
        let values = signatures.into_iter().map(|s| s.signature).collect();
        model::insert_signatures(pool, values).await?;
    }
    Ok(())
}
