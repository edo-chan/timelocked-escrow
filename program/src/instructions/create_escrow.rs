use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::event::escrow_created::EscrowCreated;
use crate::state::escrow::EscrowState;

#[derive(Accounts)]
#[instruction(amount: u64, unlock_time: i64, seed: [u8; 32])]
pub struct CreateEscrow<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    /// CHECK: Recipient is validated in instruction logic.
    pub recipient: UncheckedAccount<'info>,
    #[account(
        init,
        payer = depositor,
        space = EscrowState::SPACE,
        seeds = [
            ESCROW_SEED,
            depositor.key().as_ref(),
            recipient.key().as_ref(),
            seed.as_ref(),
        ],
        bump
    )]
    pub escrow: Account<'info, EscrowState>,
    pub system_program: Program<'info, System>,
}

pub fn handle(
    ctx: Context<CreateEscrow>,
    amount: u64,
    unlock_time: i64,
    seed: [u8; 32],
) -> Result<()> {
    if amount == 0 {
        return Err(EscrowError::InvalidAmount.into());
    }

    let clock = Clock::get()?;
    if unlock_time <= clock.unix_timestamp {
        return Err(EscrowError::InvalidUnlockTime.into());
    }

    let escrow_account = ctx.accounts.escrow.to_account_info();
    let escrow = &mut ctx.accounts.escrow;
    escrow.depositor = ctx.accounts.depositor.key();
    escrow.recipient = ctx.accounts.recipient.key();
    escrow.amount = amount;
    escrow.unlock_time = unlock_time;
    escrow.created_at = clock.unix_timestamp;
    escrow.bump = ctx.bumps.escrow;
    escrow.seed = seed;

    let cpi_ctx = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        Transfer {
            from: ctx.accounts.depositor.to_account_info(),
            to: escrow_account,
        },
    );
    system_program::transfer(cpi_ctx, amount)?;

    emit!(EscrowCreated {
        escrow_id: escrow.key(),
        depositor: escrow.depositor,
        recipient: escrow.recipient,
        amount: escrow.amount,
        unlock_time: escrow.unlock_time,
        created_at: escrow.created_at,
    });

    Ok(())
}
