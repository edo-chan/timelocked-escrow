use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{read_keypair_file, Keypair, Signer};
use std::str::FromStr;

pub fn prompt_line(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

pub fn prompt_pubkey(prompt: &str) -> io::Result<Pubkey> {
    let input = prompt_line(prompt)?;
    Pubkey::from_str(&input).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid pubkey: {err}"),
        )
    })
}

pub fn prompt_pubkey_or_default(prompt: &str) -> io::Result<Pubkey> {
    let input = prompt_line(prompt)?;
    if input.is_empty() {
        let keypair = read_default_keypair()?;
        return Ok(keypair.pubkey());
    }
    Pubkey::from_str(&input).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid pubkey: {err}"),
        )
    })
}

pub fn prompt_keypair(prompt: &str) -> io::Result<Keypair> {
    let default_path = default_keypair_path();
    let input = prompt_line(&format!("{prompt} (default: {default_path}): "))?;
    let path = if input.is_empty() {
        default_path
    } else {
        input
    };
    let expanded = expand_tilde(&path);
    read_keypair_file(expanded).map_err(|err| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("Failed to read keypair: {err}"),
        )
    })
}

pub fn prompt_seconds_from_now_with_default(prompt: &str, default_secs: u64) -> io::Result<u64> {
    let input = prompt_line(prompt)?;
    if input.is_empty() {
        return Ok(default_secs);
    }
    input.parse::<u64>().map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid seconds value: {err}"),
        )
    })
}

pub fn prompt_amount_sol(prompt: &str) -> io::Result<u64> {
    let input = prompt_line(prompt)?;
    parse_sol_to_lamports(&input)
}

pub fn current_unix_timestamp() -> i64 {
    let now = std::time::SystemTime::now();
    now.duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn default_keypair_path() -> String {
    if let Ok(path) = env::var("SOLANA_KEYPAIR") {
        return path;
    }
    let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let mut path = PathBuf::from(home);
    path.push(".config/solana/id.json");
    path.to_string_lossy().to_string()
}

fn read_default_keypair() -> io::Result<Keypair> {
    let default_path = default_keypair_path();
    let expanded = expand_tilde(&default_path);
    read_keypair_file(expanded).map_err(|err| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("Failed to read default keypair: {err}"),
        )
    })
}

fn expand_tilde(path: &str) -> String {
    if let Some(stripped) = path.strip_prefix("~/") {
        if let Ok(home) = env::var("HOME") {
            return format!("{home}/{stripped}");
        }
    }
    path.to_string()
}

fn parse_sol_to_lamports(input: &str) -> io::Result<u64> {
    let sol: f64 = input.parse().map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid SOL amount: {err}"),
        )
    })?;
    if sol < 0.0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Amount must be positive",
        ));
    }
    Ok((sol * 1_000_000_000.0).round() as u64)
}
