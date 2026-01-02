use std::io;

use crate::input::prompt_line;
use crate::types::Config;

pub fn run(config: &Config) -> io::Result<()> {
    println!("Escrow stats");
    let start_date = prompt_line("Start date (YYYY-MM-DD, blank = none): ")?;
    let end_date = prompt_line("End date (YYYY-MM-DD, blank = none): ")?;

    let mut url = super::build_url(config, "escrows/stats")?;
    {
        let mut query = url.query_pairs_mut();
        if !start_date.is_empty() {
            query.append_pair("start_date", &start_date);
        }
        if !end_date.is_empty() {
            query.append_pair("end_date", &end_date);
        }
    }

    super::send_get(url)
}
