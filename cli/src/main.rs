mod anchor;
mod args;
mod input;
mod instructions;
mod tx;
mod types;
mod web;

use std::io;

use args::load_config;

fn main() -> io::Result<()> {
    let config = load_config()?;
    instructions::run(&config)
}
