use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Amount must be greater than zero.")]
    InvalidAmount,
    #[msg("Unlock time must be in the future.")]
    InvalidUnlockTime,
    #[msg("Unlock time has not been reached.")]
    UnlockTimeNotReached,
    #[msg("Unlock time has already passed.")]
    UnlockTimePassed,
    #[msg("Seed length exceeds 32 bytes.")]
    SeedTooLong,
    #[msg("Seed does not match escrow state.")]
    SeedMismatch,
    #[msg("Escrow has insufficient funds.")]
    InsufficientFunds,
    #[msg("Lamport balance overflow.")]
    LamportOverflow,
}
