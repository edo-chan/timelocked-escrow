use std::env;
use std::io;

use crate::types::Config;

pub fn load_config() -> io::Result<Config> {
    let mut args = env::args().skip(1);
    if let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            unknown => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Unknown argument: {unknown}"),
                ));
            }
        }
    }

    if let Some(extra) = args.next() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Unexpected argument: {extra}"),
        ));
    }

    let rpc_url = env::var("RPC_URL").unwrap_or_else(|_| {
        "https://devnet.helius-rpc.com/?api-key=ef433848-f728-4a78-92a6-bcc09eaff445".to_string()
    });
    let web_url = env::var("WEB_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());

    Ok(Config {
        url: rpc_url,
        web_url,
    })
}

fn print_help() {
    println!("timelocked-escrow CLI");
    println!();
    println!("Usage: cli");
    println!();
    println!("Environment:");
    println!("  RPC_URL            Override Solana RPC URL");
    println!("  WEB_URL            Override web API base URL (default: http://localhost:3000)");
    println!();
    println!("Options:");
    println!("  -h, --help        Show this help text");
}
