use anyhow::anyhow;
use solana_transaction_status::{
    EncodedConfirmedTransactionWithStatusMeta, EncodedTransaction, UiInstruction, UiMessage,
    UiTransactionStatusMeta,
};

pub fn extract_message_and_meta(
    tx: &EncodedConfirmedTransactionWithStatusMeta,
) -> anyhow::Result<(UiMessage, UiTransactionStatusMeta)> {
    let meta = tx
        .transaction
        .meta
        .clone()
        .ok_or_else(|| anyhow!("missing meta"))?;
    let encoded = tx.transaction.transaction.clone();
    let message = match encoded {
        EncodedTransaction::Json(tx) => tx.message,
        other => {
            return Err(anyhow!("unsupported encoding: {:?}", other));
        }
    };
    Ok((message, meta))
}

pub fn extract_account_keys(message: &UiMessage) -> anyhow::Result<Vec<String>> {
    match message {
        UiMessage::Raw(raw) => Ok(raw.account_keys.clone()),
        UiMessage::Parsed(_) => Err(anyhow!("parsed messages are not supported")),
    }
}

pub fn extract_instructions(message: &UiMessage) -> Vec<UiInstruction> {
    match message {
        UiMessage::Raw(raw) => raw
            .instructions
            .iter()
            .cloned()
            .map(UiInstruction::Compiled)
            .collect(),
        UiMessage::Parsed(_) => Vec::new(),
    }
}
