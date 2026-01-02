use std::io;

use crate::input::prompt_line;
use crate::types::Config;

pub fn run(config: &Config) -> io::Result<()> {
    println!("Get escrow");
    let escrow_id = prompt_line("Escrow id (seed): ")?;
    if escrow_id.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Escrow id is required",
        ));
    }

    let path = format!("escrows/{escrow_id}");
    let url = super::build_url(config, &path)?;
    super::send_get(url)
}
