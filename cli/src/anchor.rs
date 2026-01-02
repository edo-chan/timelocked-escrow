use common::{CANCEL_DISCRIMINATOR, CREATE_ESCROW_DISCRIMINATOR, WITHDRAW_DISCRIMINATOR};

pub fn discriminator(name: &str) -> [u8; 8] {
    match name {
        "create_escrow" => CREATE_ESCROW_DISCRIMINATOR,
        "withdraw" => WITHDRAW_DISCRIMINATOR,
        "cancel" => CANCEL_DISCRIMINATOR,
        _ => [0u8; 8],
    }
}
