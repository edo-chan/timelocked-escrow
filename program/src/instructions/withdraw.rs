use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::event::escrow_withdrawn::EscrowWithdrawn;
use crate::state::escrow::EscrowState;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(seed: [u8; 32])]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,
    /// CHECK: Depositor is stored in escrow state and validated by seeds.
    pub depositor: UncheckedAccount<'info>,
    #[account(
        mut,
        has_one = recipient,
        has_one = depositor,
        seeds = [
            ESCROW_SEED,
            depositor.key().as_ref(),
            recipient.key().as_ref(),
            seed.as_ref(),
        ],
        bump = escrow.bump,
        close = recipient
    )]
    pub escrow: Account<'info, EscrowState>,
    pub system_program: Program<'info, System>,
}

pub fn handle(ctx: Context<Withdraw>, seed: [u8; 32]) -> Result<()> {
    let clock = Clock::get()?;
    let escrow = &ctx.accounts.escrow;
    if escrow.seed != seed {
        return Err(EscrowError::SeedMismatch.into());
    }
    if clock.unix_timestamp < ctx.accounts.escrow.unlock_time {
        return Err(EscrowError::UnlockTimeNotReached.into());
    }

    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.amount;
    escrow.amount = 0;

    let escrow_info = escrow.to_account_info();
    let recipient_info = ctx.accounts.recipient.to_account_info();
    **escrow_info.try_borrow_mut_lamports()? = escrow_info
        .lamports()
        .checked_sub(amount)
        .ok_or(EscrowError::InsufficientFunds)?;
    **recipient_info.try_borrow_mut_lamports()? = recipient_info
        .lamports()
        .checked_add(amount)
        .ok_or(EscrowError::LamportOverflow)?;

    emit!(EscrowWithdrawn {
        escrow_id: escrow.key(),
        recipient: ctx.accounts.recipient.key(),
        amount,
        withdrawn_at: clock.unix_timestamp,
    });

    Ok(())
}
