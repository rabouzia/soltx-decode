use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::RpcTransactionConfig;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::signature::Signature;
use solana_transaction_status::UiTransactionEncoding;
use std::str::FromStr;

const TX_HASH: &str =
    "Ahy9GEyiPzkrw54Js6rw43bD6m6V3zmDDK6nn6e8N2tskrbkiozhsMjcdBLvCgH5JAc8CFyUZiwWpyCNqQ4wmQb";
const RPC_URL: &str = "https://api.mainnet-beta.solana.com";

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tx_hash = if args.len() > 1 {
        args[1].clone()
    } else {
        "Ahy9GEyiPzkrw54Js6rw43bD6m6V3zmDDK6nn6e8N2tskrbkiozhsMjcdBLvCgH5JAc8CFyUZiwWpyCNqQ4wmQb"
            .to_string()
    };

    let client = RpcClient::new_with_commitment(RPC_URL, CommitmentConfig::confirmed());
    let sig = Signature::from_str(&tx_hash).expect("invalid signature");
    let config = RpcTransactionConfig {
        encoding: Some(UiTransactionEncoding::JsonParsed),
        commitment: Some(CommitmentConfig::confirmed()),
        max_supported_transaction_version: Some(0),
    };

    let tx = client
        .get_transaction_with_config(&sig, config)
        .expect("failed to fetch transaction");

    // ── Slot & block time ────────────────────────────────────────────────────
    println!("=== TRANSACTION METADATA ===");
    println!("signature   : {}", TX_HASH);
    println!("slot        : {}", tx.slot);

    if let Some(block_time) = tx.block_time {
        println!("block_time  : {} (unix)", block_time);
    }

    // ── Meta ─────────────────────────────────────────────────────────────────
    if let Some(meta) = &tx.transaction.meta {
        println!("fee         : {} lamports", meta.fee);
        println!("status      : {:?}", meta.status);

        println!("\n--- pre balances ---");
        for (i, b) in meta.pre_balances.iter().enumerate() {
            println!("  [{}] {} lamports", i, b);
        }

        println!("--- post balances ---");
        for (i, b) in meta.post_balances.iter().enumerate() {
            println!("  [{}] {} lamports", i, b);
        }

        match &meta.log_messages {
            solana_transaction_status::option_serializer::OptionSerializer::Some(logs) => {
                println!("\n--- logs ---");
                for log in logs {
                    println!("  {}", log);
                }
            }
            _ => {}
        }
    }

    // ── Message ───────────────────────────────────────────────────────────────
    println!("\n--- raw json ---");
    let json = serde_json::to_string_pretty(&tx.transaction).unwrap();
    println!("{}", json);
}
