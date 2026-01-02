use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::event::escrow_cancelled::EscrowCancelled;
use crate::state::escrow::EscrowState;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(seed: [u8; 32])]
pub struct Cancel<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,
    /// CHECK: Recipient is stored in escrow state and validated by seeds.
    pub recipient: UncheckedAccount<'info>,
    #[account(
        mut,
        has_one = depositor,
        has_one = recipient,
        seeds = [
            ESCROW_SEED,
            depositor.key().as_ref(),
            recipient.key().as_ref(),
            seed.as_ref(),
        ],
        bump = escrow.bump,
        close = depositor
    )]
    pub escrow: Account<'info, EscrowState>,
    pub system_program: Program<'info, System>,
}

pub fn handle(ctx: Context<Cancel>, seed: [u8; 32]) -> Result<()> {
    let clock = Clock::get()?;
    let escrow = &ctx.accounts.escrow;
    if escrow.seed != seed {
        return Err(EscrowError::SeedMismatch.into());
    }
    if clock.unix_timestamp >= ctx.accounts.escrow.unlock_time {
        return Err(EscrowError::UnlockTimePassed.into());
    }

    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.amount;
    escrow.amount = 0;

    let escrow_info = escrow.to_account_info();
    let depositor_info = ctx.accounts.depositor.to_account_info();
    **escrow_info.try_borrow_mut_lamports()? = escrow_info
        .lamports()
        .checked_sub(amount)
        .ok_or(EscrowError::InsufficientFunds)?;
    **depositor_info.try_borrow_mut_lamports()? = depositor_info
        .lamports()
        .checked_add(amount)
        .ok_or(EscrowError::LamportOverflow)?;

    emit!(EscrowCancelled {
        escrow_id: escrow.key(),
        depositor: ctx.accounts.depositor.key(),
        amount,
        cancelled_at: clock.unix_timestamp,
    });

    Ok(())
}
