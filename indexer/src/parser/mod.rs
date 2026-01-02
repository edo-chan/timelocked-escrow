mod build;
mod instruction;
mod message;

use common::{CANCEL_DISCRIMINATOR, CREATE_ESCROW_DISCRIMINATOR, WITHDRAW_DISCRIMINATOR};
use solana_transaction_status::EncodedConfirmedTransactionWithStatusMeta;
use tracing::{info, warn};

use self::build::{
    build_cancel_event, build_create_event, build_withdraw_event, CreateArgs, EventContext,
};
use self::instruction::{decode_instruction_data, parse_create_args, parse_seed_only};
use self::message::{extract_account_keys, extract_instructions, extract_message_and_meta};

#[derive(Clone, Debug)]
pub struct ParsedEvent {
    pub signature: String,
    pub idx: i64,
    pub seed: String,
    pub event_type: i32,
    pub raw_event: common::RawEvent,
}

#[derive(Clone, Debug)]
pub struct UnknownDiscriminator {
    pub idx: usize,
    pub discriminator: [u8; 8],
}

#[derive(Clone, Debug)]
pub struct ParseOutcome {
    pub events: Vec<ParsedEvent>,
    pub unknown_discriminators: Vec<UnknownDiscriminator>,
}

pub fn parse_events(
    signature: &str,
    tx: &EncodedConfirmedTransactionWithStatusMeta,
) -> anyhow::Result<ParseOutcome> {
    let meta = tx
        .transaction
        .meta
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("missing transaction meta"))?;
    if meta.err.is_some() {
        return Ok(ParseOutcome {
            events: Vec::new(),
            unknown_discriminators: Vec::new(),
        });
    }

    let (message, _meta) = extract_message_and_meta(tx)?;
    let account_keys = extract_account_keys(&message)?;
    let instructions = extract_instructions(&message);
    let slot = tx.slot as i64;
    let timestamp = tx.block_time.unwrap_or(0);

    let mut events = Vec::new();
    let mut unknown_discriminators = Vec::new();
    for (idx, instruction) in instructions.iter().enumerate() {
        let solana_transaction_status::UiInstruction::Compiled(compiled) = instruction else {
            continue;
        };
        let program_id = match instruction::account_key(&account_keys, compiled.program_id_index) {
            Ok(program_id) => program_id,
            Err(err) => {
                warn!("Skipping instruction with invalid program id index: {err}");
                continue;
            }
        };
        if program_id != crate::config::PROGRAM_ID {
            continue;
        }

        let data = match decode_instruction_data(&compiled.data) {
            Ok(data) => data,
            Err(err) => {
                info!("Skipping instruction with invalid base58 data: {err}");
                continue;
            }
        };
        if data.len() < 8 {
            continue;
        }
        let discriminator = &data[..8];

        if discriminator == CREATE_ESCROW_DISCRIMINATOR {
            let accounts = match instruction::resolve_accounts(&account_keys, compiled) {
                Ok(accounts) => accounts,
                Err(err) => {
                    warn!("Skipping create instruction with invalid accounts: {err}");
                    continue;
                }
            };
            let (amount, unlock_time, seed_bytes) = match parse_create_args(&data[8..]) {
                Ok(values) => values,
                Err(err) => {
                    warn!("Skipping create instruction with invalid data: {err}");
                    continue;
                }
            };
            let context = EventContext {
                signature,
                idx,
                slot,
                timestamp,
                accounts,
                seed_bytes,
            };
            match build_create_event(
                context,
                CreateArgs {
                    amount,
                    unlock_time,
                },
            ) {
                Ok(event) => events.push(event),
                Err(err) => {
                    warn!("Skipping create instruction with invalid context: {err}");
                }
            }
        } else if discriminator == WITHDRAW_DISCRIMINATOR {
            let accounts = match instruction::resolve_accounts(&account_keys, compiled) {
                Ok(accounts) => accounts,
                Err(err) => {
                    warn!("Skipping withdraw instruction with invalid accounts: {err}");
                    continue;
                }
            };
            let seed_bytes = match parse_seed_only(&data[8..]) {
                Ok(seed_bytes) => seed_bytes,
                Err(err) => {
                    warn!("Skipping withdraw instruction with invalid data: {err}");
                    continue;
                }
            };
            let context = EventContext {
                signature,
                idx,
                slot,
                timestamp,
                accounts,
                seed_bytes,
            };
            match build_withdraw_event(context) {
                Ok(event) => events.push(event),
                Err(err) => {
                    warn!("Skipping withdraw instruction with invalid context: {err}");
                }
            }
        } else if discriminator == CANCEL_DISCRIMINATOR {
            let accounts = match instruction::resolve_accounts(&account_keys, compiled) {
                Ok(accounts) => accounts,
                Err(err) => {
                    warn!("Skipping cancel instruction with invalid accounts: {err}");
                    continue;
                }
            };
            let seed_bytes = match parse_seed_only(&data[8..]) {
                Ok(seed_bytes) => seed_bytes,
                Err(err) => {
                    warn!("Skipping cancel instruction with invalid data: {err}");
                    continue;
                }
            };
            let context = EventContext {
                signature,
                idx,
                slot,
                timestamp,
                accounts,
                seed_bytes,
            };
            match build_cancel_event(context) {
                Ok(event) => events.push(event),
                Err(err) => {
                    warn!("Skipping cancel instruction with invalid context: {err}");
                }
            }
        } else {
            let mut discriminator_bytes = [0u8; 8];
            discriminator_bytes.copy_from_slice(discriminator);
            unknown_discriminators.push(UnknownDiscriminator {
                idx,
                discriminator: discriminator_bytes,
            });
        }
    }

    Ok(ParseOutcome {
        events,
        unknown_discriminators,
    })
}
