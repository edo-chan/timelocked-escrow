use anchor_lang::prelude::*;

#[event]
pub struct EscrowWithdrawn {
    pub escrow_id: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub withdrawn_at: i64,
}
