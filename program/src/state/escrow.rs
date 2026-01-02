use anchor_lang::prelude::*;

#[account]
#[derive(Debug)]
pub struct EscrowState {
    pub depositor: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub unlock_time: i64,
    pub created_at: i64,
    pub bump: u8,
    pub seed: [u8; 32],
}

impl EscrowState {
    pub const SPACE: usize = 8 + 32 + 32 + 8 + 8 + 8 + 1 + 32;
}
