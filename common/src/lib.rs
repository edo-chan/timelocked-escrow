use serde::{Deserialize, Serialize};

#[allow(dead_code)]
mod program_constants {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../program/src/constants.rs"
    ));
}

pub const EVENT_TYPE_CREATE: i32 = 0;
pub const EVENT_TYPE_WITHDRAW: i32 = 1;
pub const EVENT_TYPE_CANCEL: i32 = 2;

pub const CREATE_ESCROW_DISCRIMINATOR: [u8; 8] = program_constants::CREATE_ESCROW_DISCRIMINATOR;
pub const WITHDRAW_DISCRIMINATOR: [u8; 8] = program_constants::WITHDRAW_DISCRIMINATOR;
pub const CANCEL_DISCRIMINATOR: [u8; 8] = program_constants::CANCEL_DISCRIMINATOR;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event_type", content = "data")]
pub enum RawEvent {
    #[serde(rename = "EscrowCreated")]
    Create(CreateEvent),
    #[serde(rename = "EscrowWithdrawn")]
    Withdrawl(WithdrawlEvent),
    #[serde(rename = "EscrowCancelled")]
    Cancel(CancelEvent),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateEvent {
    pub escrow_id: String,
    pub depositor: String,
    pub recipient: String,
    pub amount_lamports: u64,
    pub unlock_time: i64,
    pub created_at: i64,
    pub slot: i64,
    pub signature: String,
    pub timestamp: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WithdrawlEvent {
    pub escrow_id: String,
    pub recipient: String,
    pub amount_lamports: Option<u64>,
    pub slot: i64,
    pub signature: String,
    pub timestamp: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CancelEvent {
    pub escrow_id: String,
    pub depositor: String,
    pub amount_lamports: Option<u64>,
    pub slot: i64,
    pub signature: String,
    pub timestamp: i64,
}

impl RawEvent {
    pub fn event_type(&self) -> i32 {
        match self {
            RawEvent::Create(_) => EVENT_TYPE_CREATE,
            RawEvent::Withdrawl(_) => EVENT_TYPE_WITHDRAW,
            RawEvent::Cancel(_) => EVENT_TYPE_CANCEL,
        }
    }

    pub fn event_name(&self) -> &'static str {
        match self {
            RawEvent::Create(_) => "EscrowCreated",
            RawEvent::Withdrawl(_) => "EscrowWithdrawn",
            RawEvent::Cancel(_) => "EscrowCancelled",
        }
    }

    pub fn escrow_id(&self) -> &str {
        match self {
            RawEvent::Create(event) => &event.escrow_id,
            RawEvent::Withdrawl(event) => &event.escrow_id,
            RawEvent::Cancel(event) => &event.escrow_id,
        }
    }

    pub fn depositor(&self) -> Option<&str> {
        match self {
            RawEvent::Create(event) => Some(&event.depositor),
            RawEvent::Cancel(event) => Some(&event.depositor),
            RawEvent::Withdrawl(_) => None,
        }
    }

    pub fn recipient(&self) -> Option<&str> {
        match self {
            RawEvent::Create(event) => Some(&event.recipient),
            RawEvent::Withdrawl(event) => Some(&event.recipient),
            RawEvent::Cancel(_) => None,
        }
    }

    pub fn amount_lamports(&self) -> Option<u64> {
        match self {
            RawEvent::Create(event) => Some(event.amount_lamports),
            RawEvent::Withdrawl(event) => event.amount_lamports,
            RawEvent::Cancel(event) => event.amount_lamports,
        }
    }

    pub fn created_at(&self) -> Option<i64> {
        match self {
            RawEvent::Create(event) => Some(event.created_at),
            _ => None,
        }
    }

    pub fn slot(&self) -> i64 {
        match self {
            RawEvent::Create(event) => event.slot,
            RawEvent::Withdrawl(event) => event.slot,
            RawEvent::Cancel(event) => event.slot,
        }
    }

    pub fn signature(&self) -> &str {
        match self {
            RawEvent::Create(event) => &event.signature,
            RawEvent::Withdrawl(event) => &event.signature,
            RawEvent::Cancel(event) => &event.signature,
        }
    }

    pub fn timestamp(&self) -> i64 {
        match self {
            RawEvent::Create(event) => event.timestamp,
            RawEvent::Withdrawl(event) => event.timestamp,
            RawEvent::Cancel(event) => event.timestamp,
        }
    }

    pub fn set_amount_lamports(&mut self, amount: u64) -> bool {
        match self {
            RawEvent::Create(_) => false,
            RawEvent::Withdrawl(event) => {
                event.amount_lamports = Some(amount);
                true
            }
            RawEvent::Cancel(event) => {
                event.amount_lamports = Some(amount);
                true
            }
        }
    }

    pub fn data_json(&self) -> serde_json::Value {
        match self {
            RawEvent::Create(event) => serde_json::to_value(event).unwrap_or_default(),
            RawEvent::Withdrawl(event) => serde_json::to_value(event).unwrap_or_default(),
            RawEvent::Cancel(event) => serde_json::to_value(event).unwrap_or_default(),
        }
    }
}
