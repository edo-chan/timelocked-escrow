use solana_sdk::pubkey::Pubkey;

pub const PROGRAM_ID: &str = "7H32igLYq4yqqj7eAjEoou2hH1TSV8WuYMp93sETa9P4";
pub const DB_URL: &str = "postgres://postgres:postgres@localhost:5432/timelocked_escrow";
pub const RPC_URL: &str =
    "https://devnet.helius-rpc.com/?api-key=ef433848-f728-4a78-92a6-bcc09eaff445";
pub const LATEST_LIMIT: usize = 10;
pub const POLL_INTERVAL_SECS: u64 = 10;

pub fn program_pubkey() -> anyhow::Result<Pubkey> {
    Ok(PROGRAM_ID.parse()?)
}
