pub fn print_instructions() {
    println!("Program instructions:");
    println!("  create_escrow: depositor creates a PDA escrow and transfers SOL into it.");
    println!("    - amount > 0, unlock_time > current time");
    println!("  withdraw: recipient withdraws SOL after unlock time.");
    println!("    - signer is recipient, current time >= unlock_time");
    println!("  cancel: depositor cancels before unlock and reclaims SOL.");
    println!("    - signer is depositor, current time < unlock_time");
    println!();
    println!("Escrow state:");
    println!("  depositor: Pubkey");
    println!("  recipient: Pubkey");
    println!("  amount: u64");
    println!("  unlock_time: i64");
    println!("  created_at: i64");
    println!("  bump: u8");
    println!("  seed_len: u8");
    println!("  seed: [u8; 32]");
}
