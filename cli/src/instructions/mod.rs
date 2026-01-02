mod cancel;
mod create;
mod withdraw;

use std::io;

use crate::input::prompt_line;
use crate::types::Config;
use crate::web;

pub fn run(config: &Config) -> io::Result<()> {
    loop {
        println!("Timelocked Escrow CLI");
        println!("---------------------");
        println!("  1) Interact with program");
        println!("  2) Web API");
        println!("  3) Exit");
        println!();

        let choice = prompt_line("Enter choice (1-3): ")?;
        match choice.as_str() {
            "1" => run_program_menu(config)?,
            "2" => web::run(config)?,
            "3" => return Ok(()),
            _ => {
                println!("Invalid selection.");
            }
        }
        println!();
    }
}

fn run_program_menu(config: &Config) -> io::Result<()> {
    loop {
        println!("Program actions");
        println!("---------------");
        println!("  1) Create escrow");
        println!("  2) Withdraw");
        println!("  3) Cancel");
        println!("  4) Back");
        println!();

        let choice = prompt_line("Enter choice (1-4): ")?;
        match choice.as_str() {
            "1" => create::run(config)?,
            "2" => withdraw::run(config)?,
            "3" => cancel::run(config)?,
            "4" => return Ok(()),
            _ => {
                println!("Invalid selection.");
            }
        }
        println!();
    }
}
