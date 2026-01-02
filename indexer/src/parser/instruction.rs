use anyhow::{anyhow, Context};
use solana_transaction_status::UiCompiledInstruction;

pub fn decode_instruction_data(data: &str) -> anyhow::Result<Vec<u8>> {
    bs58::decode(data)
        .into_vec()
        .context("invalid base58 instruction data")
}

pub fn parse_create_args(data: &[u8]) -> anyhow::Result<(u64, i64, [u8; 32])> {
    if data.len() < 8 + 8 + 32 {
        return Err(anyhow!("create escrow data too short"));
    }
    let amount = u64::from_le_bytes(data[0..8].try_into().context("amount bytes")?);
    let unlock_time = i64::from_le_bytes(data[8..16].try_into().context("unlock time bytes")?);
    let seed = data[16..48].try_into().context("seed bytes")?;
    Ok((amount, unlock_time, seed))
}

pub fn parse_seed_only(data: &[u8]) -> anyhow::Result<[u8; 32]> {
    if data.len() < 32 {
        return Err(anyhow!("seed data too short"));
    }
    data[0..32].try_into().context("seed bytes")
}

pub fn account_key(keys: &[String], idx: u8) -> anyhow::Result<String> {
    keys.get(idx as usize)
        .cloned()
        .ok_or_else(|| anyhow!("missing account key at index {}", idx))
}

pub fn resolve_accounts(
    keys: &[String],
    compiled: &UiCompiledInstruction,
) -> anyhow::Result<Vec<String>> {
    compiled
        .accounts
        .iter()
        .map(|idx| account_key(keys, *idx))
        .collect()
}
