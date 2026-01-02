use std::io;

use solana_client::rpc_client::RpcClient;
use solana_sdk::signature::Signature;
use solana_sdk::transaction::Transaction;

pub fn send_with_logs(client: &RpcClient, tx: &Transaction) -> io::Result<Signature> {
    let sim = client
        .simulate_transaction(tx)
        .map_err(|err| io::Error::other(err.to_string()))?;
    if let Some(err) = sim.value.err {
        eprintln!("Simulation failed: {err:?}");
        if let Some(logs) = sim.value.logs {
            for line in logs {
                eprintln!("{line}");
            }
        }
        return Err(io::Error::other("Transaction simulation failed"));
    }

    client
        .send_and_confirm_transaction(tx)
        .map_err(|err| io::Error::other(err.to_string()))
}
