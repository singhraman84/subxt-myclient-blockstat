// This code accept block numbers in CLI as cargo run --bin block_stat <start_block_number> <end_block_number> example:
// cargo run --bin block_stat 402 410
// And calculate number of extrinsics and block size in bytes for all blocks from 402 to 410 (example) and also cummulative extrinsics size and total bytes. 

use std::env;
use sp_runtime::codec::Encode;
use serde_json::Value;
use subxt::{OnlineClient, PolkadotConfig};
use subxt::backend::rpc::{RpcClient, RpcParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: cargo run -- <start_block> <end_block>");
        return Ok(());
    }

    let start_block: u32 = args[1].parse()?;
    let end_block: u32 = args[2].parse()?;

    let url = "ws://127.0.0.1:9944";

    let rpc_client = RpcClient::from_url(url).await?;
    let _api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client.clone()).await?;

    println!("Connected to node");
    println!("Analyzing blocks {} to {}", start_block, end_block);

    let mut total_extrinsics = 0usize;
    let mut total_bytes = 0usize;

    for block_number in start_block..=end_block {

        // Find block and hash
        let mut params = RpcParams::new();
        params.push(block_number)?;

        let hash_resp: Value = rpc_client
            .request("chain_getBlockHash", params)
            .await?;

        let hash: Option<String> = serde_json::from_value(hash_resp)?;

        let Some(hash) = hash else {
            println!("Block {} not found", block_number);
            continue;
        };

        // Extract the block data
        let mut params = RpcParams::new();
        params.push(hash.clone())?;

        let block_resp: Value = rpc_client
            .request("chain_getBlock", params)
            .await?;

        // Extract the extrinsics information
        let extrinsics_count = block_resp["block"]["extrinsics"]
            .as_array()
            .map(|v| v.len())
            .unwrap_or(0);

        let block_size = serde_json::to_vec(&block_resp)?.len();
        
        // Print the individual block information: Number of transactions and block size in bytes
        println!(
            "Block {:>6} | txs: {:>3} | size: {:>6} bytes",
            block_number,
            extrinsics_count,
            block_size
        );

        total_extrinsics += extrinsics_count;
        total_bytes += block_size;
    }
    
    // Print the cummulative block statistics (for number of transactions and byte size only)
    println!("\n==============================");
    println!("Range           : {} - {}", start_block, end_block);
    println!("Total extrinsics: {}", total_extrinsics);
    println!("Total bytes     : {}", total_bytes);
    println!("==============================");

    Ok(())
}
