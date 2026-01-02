mod escrows_get;
mod escrows_list;
mod escrows_stats;
mod events;
mod health;

use std::io;

use reqwest::Url;

use crate::input::prompt_line;
use crate::types::Config;

pub fn run(config: &Config) -> io::Result<()> {
    loop {
        println!("Web API options:");
        println!("  1) List escrows");
        println!("  2) Get escrow");
        println!("  3) Escrow stats");
        println!("  4) List events");
        println!("  5) Health");
        println!("  6) Back");
        println!();

        let choice = prompt_line("Enter choice (1-6): ")?;
        match choice.as_str() {
            "1" => escrows_list::run(config)?,
            "2" => escrows_get::run(config)?,
            "3" => escrows_stats::run(config)?,
            "4" => events::run(config)?,
            "5" => health::run(config)?,
            "6" => return Ok(()),
            _ => println!("Invalid selection."),
        }
        println!();
    }
}

fn build_url(config: &Config, path: &str) -> io::Result<Url> {
    let base = config.web_url();
    let base = base.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    Url::parse(&format!("{base}/{path}")).map_err(|err| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid web URL: {err}"),
        )
    })
}

fn send_get(url: Url) -> io::Result<()> {
    let body = fetch_body(url)?;

    println!("--- Response ---");
    match serde_json::from_str::<serde_json::Value>(&body) {
        Ok(value) => {
            let pretty =
                serde_json::to_string_pretty(&value).map_err(|err| io::Error::other(err.to_string()))?;
            println!("{pretty}");
        }
        Err(_) => {
            println!("{body}");
        }
    }
    Ok(())
}

fn fetch_body(url: Url) -> io::Result<String> {
    println!();
    println!("--- Request ---");
    println!("GET {url}");
    println!();

    let response = reqwest::blocking::Client::new()
        .get(url.clone())
        .send()
        .map_err(to_io_error)?;
    let status = response.status();
    let body = response.text().map_err(to_io_error)?;
    if !status.is_success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("Request failed ({status}): {body}"),
        ));
    }
    Ok(body)
}

fn to_io_error(err: reqwest::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, err.to_string())
}
