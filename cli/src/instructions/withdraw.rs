use std::io;
use std::str::FromStr;

use borsh::{to_vec, BorshSerialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::instruction::{AccountMeta, Instruction};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Signer;
use solana_sdk::system_program;
use solana_sdk::transaction::Transaction;

use crate::anchor::discriminator;
use crate::input::{prompt_keypair, prompt_pubkey, prompt_pubkey_or_default};
use crate::tx::send_with_logs;
use crate::types::Config;

const PROGRAM_ID: &str = "7H32igLYq4yqqj7eAjEoou2hH1TSV8WuYMp93sETa9P4";
const ESCROW_SEED: &[u8] = b"escrow";

#[derive(BorshSerialize)]
struct SeedArgs {
    seed: [u8; 32],
}

pub fn run(config: &Config) -> io::Result<()> {
    let recipient = prompt_keypair("Recipient keypair path (blank = default):")?;
    let depositor = prompt_pubkey_or_default("Depositor pubkey (blank = default keypair): ")?;
    let seed_pubkey = prompt_pubkey("Seed pubkey from create: ")?;
    let seed = seed_pubkey.to_bytes();

    let program_id = Pubkey::from_str(PROGRAM_ID).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid program id: {err}"),
        )
    })?;
    let recipient_pubkey = recipient.pubkey();
    let escrow_pubkey = Pubkey::find_program_address(
        &escrow_seeds(&depositor, &recipient_pubkey, &seed),
        &program_id,
    )
    .0;

    let args = SeedArgs { seed };
    let data = build_data("withdraw", &args)?;

    let accounts = vec![
        AccountMeta::new(recipient_pubkey, true),
        AccountMeta::new_readonly(depositor, false),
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
        Some(&recipient_pubkey),
        &[&recipient],
        recent_blockhash,
    );
    let signature = send_with_logs(&client, &tx)?;
    println!("Withdraw signature: {}", signature);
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
