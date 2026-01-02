use std::io;

use serde::Deserialize;
use serde_json::Value;

use crate::input::prompt_line;
use crate::types::Config;

#[derive(Deserialize)]
struct EventsResponse {
    events: Vec<EventItem>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct EventItem {
    signature: String,
    slot: i64,
    timestamp: String,
    event_type: String,
    data: Value,
}

pub fn run(config: &Config) -> io::Result<()> {
    println!("List events");
    let limit = prompt_line("Limit (blank = default): ")?;
    let cursor = prompt_line("Cursor (signature:idx, blank = none): ")?;
    let event_type = prompt_line("Event type (create/withdraw/cancel or 0/1/2, blank = all): ")?;
    let event_type = parse_event_type(&event_type)?;

    let mut url = super::build_url(config, "events")?;
    {
        let mut query = url.query_pairs_mut();
        if !limit.is_empty() {
            query.append_pair("limit", &limit);
        }
        if !cursor.is_empty() {
            query.append_pair("cursor", &cursor);
        }
        if let Some(event_type) = event_type {
            query.append_pair("event_type", &event_type.to_string());
        }
    }

    let body = super::fetch_body(url)?;
    println!("--- Response ---");
    let response: EventsResponse = serde_json::from_str(&body).map_err(|err| {
        let snippet = body.chars().take(400).collect::<String>();
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Failed to parse events response: {err}\nBody: {snippet}"),
        )
    })?;

    if response.events.is_empty() {
        println!("No events.");
    } else {
        for (idx, event) in response.events.iter().enumerate() {
            println!(
                "{}) {} @ slot {} ({})",
                idx + 1,
                event.event_type,
                event.slot,
                event.timestamp
            );
            println!("   signature: {}", event.signature);
            let pretty = serde_json::to_string_pretty(&event.data)
                .map_err(|err| io::Error::other(err.to_string()))?;
            for line in pretty.lines() {
                println!("   {line}");
            }
            println!();
        }
    }

    if let Some(cursor) = response.next_cursor {
        println!("next_cursor: {cursor}");
    }

    Ok(())
}

fn parse_event_type(value: &str) -> io::Result<Option<i32>> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let normalized = trimmed.to_lowercase();
    let parsed = match normalized.as_str() {
        "0" | "create" | "created" | "escrowcreated" => 0,
        "1" | "withdraw" | "withdrawn" | "escrowwithdrawn" => 1,
        "2" | "cancel" | "cancelled" | "escrowcancelled" => 2,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Event type must be create/withdraw/cancel or 0/1/2",
            ));
        }
    };
    Ok(Some(parsed))
}
