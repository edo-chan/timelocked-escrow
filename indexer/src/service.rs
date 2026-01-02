use anyhow::Context;
use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::RpcTransactionConfig;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::signature::Signature;
use solana_transaction_status::UiTransactionEncoding;
use std::fmt::Write;
use std::str::FromStr;
use tracing::info;

use crate::config;
use crate::model;
use crate::parser::{self, ParsedEvent};
use common::{EVENT_TYPE_CANCEL, EVENT_TYPE_CREATE, EVENT_TYPE_WITHDRAW};

pub fn rpc_client(url: &str) -> RpcClient {
    RpcClient::new_with_commitment(url.to_string(), CommitmentConfig::confirmed())
}

pub async fn process_pending(rpc: &RpcClient, pool: &sqlx::PgPool) -> anyhow::Result<()> {
    loop {
        let signatures = model::fetch_dirty_signatures(pool, config::BATCH_LIMIT).await?;
        if signatures.is_empty() {
            info!("No dirty signatures to process");
            break;
        }

        for signature in signatures {
            if let Err(err) = process_signature(rpc, pool, &signature).await {
                eprintln!("Failed to process signature {}: {:?}", signature, err);
                let mut tx = pool.begin().await?;
                model::mark_signature_error(&mut tx, &signature, &err.to_string()).await?;
                tx.commit().await?;
            }
        }
    }

    Ok(())
}

async fn process_signature(
    rpc: &RpcClient,
    pool: &sqlx::PgPool,
    signature: &str,
) -> anyhow::Result<()> {
    let sig = Signature::from_str(signature).context("invalid signature")?;
    let tx = rpc
        .get_transaction_with_config(
            &sig,
            RpcTransactionConfig {
                encoding: Some(UiTransactionEncoding::Json),
                commitment: Some(CommitmentConfig::confirmed()),
                max_supported_transaction_version: Some(0),
            },
        )
        .with_context(|| format!("failed to fetch transaction {}", signature))?;

    let outcome = parser::parse_events(signature, &tx)?;
    info!("Parsed {} events from {}", outcome.events.len(), signature);
    let mut tx_db = pool.begin().await?;
    for event in &outcome.events {
        model::insert_raw_event(&mut tx_db, event).await?;
        update_escrow_state(&mut tx_db, event).await?;
    }
    if let Some(message) = unknown_discriminator_message(&outcome.unknown_discriminators) {
        model::mark_signature_error(&mut tx_db, signature, &message).await?;
    } else {
        model::mark_signature_clean(&mut tx_db, signature).await?;
    }
    tx_db.commit().await?;
    Ok(())
}

fn unknown_discriminator_message(
    unknowns: &[parser::UnknownDiscriminator],
) -> Option<String> {
    if unknowns.is_empty() {
        return None;
    }

    let parts: Vec<String> = unknowns
        .iter()
        .map(|unknown| {
            format!(
                "idx {}: 0x{}",
                unknown.idx,
                hex_bytes(&unknown.discriminator)
            )
        })
        .collect();

    Some(format!(
        "unknown instruction discriminator(s): {}",
        parts.join(", ")
    ))
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut value = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(value, "{:02x}", byte);
    }
    value
}

async fn update_escrow_state(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &ParsedEvent,
) -> anyhow::Result<()> {
    match event.event_type {
        EVENT_TYPE_CREATE => apply_create(tx, event).await,
        EVENT_TYPE_WITHDRAW => apply_withdraw(tx, event).await,
        EVENT_TYPE_CANCEL => apply_cancel(tx, event).await,
        _ => Ok(()),
    }
}

async fn apply_create(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &ParsedEvent,
) -> anyhow::Result<()> {
    let depositor = event.raw_event.depositor().context("missing depositor")?;
    let recipient = event.raw_event.recipient().context("missing recipient")?;
    let amount = event
        .raw_event
        .amount_lamports()
        .context("missing amount")?;
    let created_at = event
        .raw_event
        .created_at()
        .unwrap_or_else(|| chrono::Utc::now().timestamp());

    model::insert_escrow(
        tx,
        &event.seed,
        depositor,
        recipient,
        amount as i64,
        created_at,
    )
    .await
}

async fn apply_withdraw(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &ParsedEvent,
) -> anyhow::Result<()> {
    let withdrawn_at = {
        let value = event.raw_event.timestamp();
        if value > 0 {
            value
        } else {
            chrono::Utc::now().timestamp()
        }
    };

    let amount = model::fetch_escrow_amount(tx, &event.seed).await?;
    if let Some(amount) = amount {
        if let Ok(amount) = u64::try_from(amount) {
            let mut raw_event = event.raw_event.clone();
            if raw_event.set_amount_lamports(amount) {
                model::update_raw_event(tx, &event.signature, event.idx, &raw_event).await?;
            }
        }
    }

    model::mark_escrow_withdrawn(tx, &event.seed, withdrawn_at).await
}

async fn apply_cancel(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &ParsedEvent,
) -> anyhow::Result<()> {
    let cancelled_at = {
        let value = event.raw_event.timestamp();
        if value > 0 {
            value
        } else {
            chrono::Utc::now().timestamp()
        }
    };

    let amount = model::fetch_escrow_amount(tx, &event.seed).await?;
    if let Some(amount) = amount {
        if let Ok(amount) = u64::try_from(amount) {
            let mut raw_event = event.raw_event.clone();
            if raw_event.set_amount_lamports(amount) {
                model::update_raw_event(tx, &event.signature, event.idx, &raw_event).await?;
            }
        }
    }

    model::mark_escrow_cancelled(tx, &event.seed, cancelled_at).await
}
