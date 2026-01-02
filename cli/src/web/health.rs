use std::io;

use crate::types::Config;

pub fn run(config: &Config) -> io::Result<()> {
    println!("Health");
    let url = super::build_url(config, "health")?;
    super::send_get(url)
}
