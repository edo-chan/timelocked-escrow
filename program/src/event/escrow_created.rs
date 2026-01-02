use anchor_lang::prelude::*;

#[event]
pub struct EscrowCreated {
    pub escrow_id: Pubkey,
    pub depositor: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub unlock_time: i64,
    pub created_at: i64,
}
