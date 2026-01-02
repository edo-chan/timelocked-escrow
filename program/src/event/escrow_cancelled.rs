use anchor_lang::prelude::*;

#[event]
pub struct EscrowCancelled {
    pub escrow_id: Pubkey,
    pub depositor: Pubkey,
    pub amount: u64,
    pub cancelled_at: i64,
}
