use anyhow::Context;
use common::{
    CancelEvent, CreateEvent, RawEvent, WithdrawlEvent, EVENT_TYPE_CANCEL, EVENT_TYPE_CREATE,
    EVENT_TYPE_WITHDRAW,
};
use solana_sdk::pubkey::Pubkey;

use crate::parser::ParsedEvent;

pub struct EventContext<'a> {
    pub signature: &'a str,
    pub idx: usize,
    pub slot: i64,
    pub timestamp: i64,
    pub accounts: Vec<String>,
    pub seed_bytes: [u8; 32],
}

pub struct CreateArgs {
    pub amount: u64,
    pub unlock_time: i64,
}

pub fn build_create_event(ctx: EventContext<'_>, args: CreateArgs) -> anyhow::Result<ParsedEvent> {
    let seed_pubkey = Pubkey::new_from_array(ctx.seed_bytes);
    let seed = seed_pubkey.to_string();
    let escrow_id = ctx
        .accounts
        .get(2)
        .cloned()
        .context("missing escrow account")?;
    let depositor = ctx
        .accounts
        .first()
        .cloned()
        .context("missing depositor account")?;
    let recipient = ctx
        .accounts
        .get(1)
        .cloned()
        .context("missing recipient account")?;
    let raw_event = RawEvent::Create(CreateEvent {
        escrow_id,
        depositor,
        recipient,
        amount_lamports: args.amount,
        unlock_time: args.unlock_time,
        created_at: ctx.timestamp,
        slot: ctx.slot,
        signature: ctx.signature.to_string(),
        timestamp: ctx.timestamp,
    });

    Ok(ParsedEvent {
        signature: ctx.signature.to_string(),
        idx: ctx.idx as i64,
        seed,
        event_type: EVENT_TYPE_CREATE,
        raw_event,
    })
}

pub fn build_withdraw_event(ctx: EventContext<'_>) -> anyhow::Result<ParsedEvent> {
    let seed_pubkey = Pubkey::new_from_array(ctx.seed_bytes);
    let seed = seed_pubkey.to_string();
    let escrow_id = ctx
        .accounts
        .get(2)
        .cloned()
        .context("missing escrow account")?;
    let recipient = ctx
        .accounts
        .first()
        .cloned()
        .context("missing recipient account")?;
    let raw_event = RawEvent::Withdrawl(WithdrawlEvent {
        escrow_id,
        recipient,
        amount_lamports: None,
        slot: ctx.slot,
        signature: ctx.signature.to_string(),
        timestamp: ctx.timestamp,
    });

    Ok(ParsedEvent {
        signature: ctx.signature.to_string(),
        idx: ctx.idx as i64,
        seed,
        event_type: EVENT_TYPE_WITHDRAW,
        raw_event,
    })
}

pub fn build_cancel_event(ctx: EventContext<'_>) -> anyhow::Result<ParsedEvent> {
    let seed_pubkey = Pubkey::new_from_array(ctx.seed_bytes);
    let seed = seed_pubkey.to_string();
    let escrow_id = ctx
        .accounts
        .get(2)
        .cloned()
        .context("missing escrow account")?;
    let depositor = ctx
        .accounts
        .first()
        .cloned()
        .context("missing depositor account")?;
    let raw_event = RawEvent::Cancel(CancelEvent {
        escrow_id,
        depositor,
        amount_lamports: None,
        slot: ctx.slot,
        signature: ctx.signature.to_string(),
        timestamp: ctx.timestamp,
    });

    Ok(ParsedEvent {
        signature: ctx.signature.to_string(),
        idx: ctx.idx as i64,
        seed,
        event_type: EVENT_TYPE_CANCEL,
        raw_event,
    })
}
