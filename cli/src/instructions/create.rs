use std::io;
use std::str::FromStr;

use borsh::{to_vec, BorshSerialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::system_program;
use solana_sdk::transaction::Transaction;

use crate::anchor::discriminator;
use crate::input::{
    current_unix_timestamp, prompt_amount_sol, prompt_keypair, prompt_pubkey_or_default,
    prompt_seconds_from_now_with_default,
};
use crate::tx::send_with_logs;
use crate::types::Config;

const PROGRAM_ID: &str = "7H32igLYq4yqqj7eAjEoou2hH1TSV8WuYMp93sETa9P4";
const ESCROW_SEED: &[u8] = b"escrow";

#[derive(BorshSerialize)]
struct CreateEscrowArgs {
    amount: u64,
    unlock_time: i64,
    seed: [u8; 32],
}

pub fn run(config: &Config) -> io::Result<()> {
    let depositor = prompt_keypair("Depositor keypair path")?;
    let recipient = prompt_pubkey_or_default("Recipient pubkey (blank = default keypair): ")?;
    let amount = prompt_amount_sol("Amount (SOL): ")?;
    let seconds = prompt_seconds_from_now_with_default(
        "Unlock time in seconds from now (default: 60): ",
        60,
    )?;
    let seed_pubkey = Keypair::new().pubkey();
    println!(
        "Seed pubkey (save this for withdraw/cancel): {}",
        seed_pubkey
    );
    let seed = seed_pubkey.to_bytes();

    let unlock_time = current_unix_timestamp() + seconds as i64;
    let program_id = Pubkey::from_str(PROGRAM_ID).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid program id: {err}"),
        )
    })?;
    let depositor_pubkey = depositor.pubkey();
    let escrow_pubkey = Pubkey::find_program_address(
        &escrow_seeds(&depositor_pubkey, &recipient, &seed),
        &program_id,
    )
    .0;

    let args = CreateEscrowArgs {
        amount,
        unlock_time,
        seed,
    };
    let data = build_data("create_escrow", &args)?;

    let accounts = vec![
        AccountMeta::new(depositor_pubkey, true),
        AccountMeta::new_readonly(recipient, false),
        AccountMeta::new(escrow_pubkey, false),
        AccountMeta::new_readonly(system_program::ID, false),
    ];
    let instruction = Instruction {
        program_id,
        accounts,
        data,
    };

    let client = RpcClient::new(config.rpc_url());
    let recent_blockhash = client
        .get_latest_blockhash()
        .map_err(|err| io::Error::other(err.to_string()))?;
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&depositor_pubkey),
        &[&depositor],
        recent_blockhash,
    );
    let signature = send_with_logs(&client, &tx)?;
    println!("Create escrow signature: {}", signature);
    Ok(())
}

fn escrow_seeds<'a>(
    depositor: &'a Pubkey,
    recipient: &'a Pubkey,
    seed: &'a [u8; 32],
) -> [&'a [u8]; 4] {
    [
        ESCROW_SEED,
        depositor.as_ref(),
        recipient.as_ref(),
        seed.as_ref(),
    ]
}

fn build_data(name: &str, args: &impl BorshSerialize) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    data.extend_from_slice(&discriminator(name));
    data.extend_from_slice(
        &to_vec(args).map_err(|err| io::Error::other(format!("Serialize args failed: {err}")))?,
    );
    Ok(data)
}
