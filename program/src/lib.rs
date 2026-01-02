#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

declare_id!("7H32igLYq4yqqj7eAjEoou2hH1TSV8WuYMp93sETa9P4");

pub mod constants;
pub mod error;
pub mod event;
pub mod instructions;
pub mod state;

use instructions::cancel::Cancel;
use instructions::cancel::__client_accounts_cancel;
use instructions::create_escrow::CreateEscrow;
use instructions::create_escrow::__client_accounts_create_escrow;
use instructions::withdraw::Withdraw;
use instructions::withdraw::__client_accounts_withdraw;

#[program]
pub mod timelocked_escrow {
    use super::*;

    pub fn create_escrow(
        ctx: Context<CreateEscrow>,
        amount: u64,
        unlock_time: i64,
        seed: [u8; 32],
    ) -> Result<()> {
        crate::instructions::create_escrow::handle(ctx, amount, unlock_time, seed)
    }

    pub fn withdraw(ctx: Context<Withdraw>, seed: [u8; 32]) -> Result<()> {
        crate::instructions::withdraw::handle(ctx, seed)
    }

    pub fn cancel(ctx: Context<Cancel>, seed: [u8; 32]) -> Result<()> {
        crate::instructions::cancel::handle(ctx, seed)
    }
}
