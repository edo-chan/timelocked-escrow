use std::io;

use crate::input::prompt_line;
use crate::types::Config;

pub fn run(config: &Config) -> io::Result<()> {
    println!("List escrows");
    let limit = prompt_line("Limit (blank = default): ")?;
    let cursor = prompt_line("Cursor (seed, blank = none): ")?;
    let status = prompt_line("Status (pending/completed/cancelled, blank = all): ")?;
    let depositor = prompt_line("Depositor pubkey (blank = any): ")?;
    let recipient = prompt_line("Recipient pubkey (blank = any): ")?;

    let mut url = super::build_url(config, "escrows")?;
    {
        let mut query = url.query_pairs_mut();
        if !limit.is_empty() {
            query.append_pair("limit", &limit);
        }
        if !cursor.is_empty() {
            query.append_pair("cursor", &cursor);
        }
        if !status.is_empty() {
            query.append_pair("status", &status);
        }
        if !depositor.is_empty() {
            query.append_pair("depositor", &depositor);
        }
        if !recipient.is_empty() {
            query.append_pair("recipient", &recipient);
        }
    }

    super::send_get(url)
}
