// This code can be run to print the number of extrinsics, blocksize in bytes and a timestamp for each finalised block numbers providedin CLI
// to run this code:
//cargo run --bin block_stat -- 430 490
// where 430  is the start block and 490 is the end block. This code will display extrinsics count, blocksize in bytes nad timestampt for all blocks between start and end block numbers provided including the block numbers provided 

use parity_scale_codec::{Compact, Encode};
use std::env;
use subxt::backend::{legacy::LegacyRpcMethods, rpc::RpcClient};
use subxt::{OnlineClient, PolkadotConfig};

#[subxt::subxt(runtime_metadata_path = "solochain_metadata.scale")]
pub mod node_runtime {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <start_block> <end_block>", args[0]);
        std::process::exit(1);
    }
    // Accept the arguements to fetch the start block number and end block number 
    let start_block: u32 = args[1].parse()?;
    let end_block: u32 = args[2].parse()?;

    if start_block > end_block {
        eprintln!("start_block must be <= end_block");
        std::process::exit(1);
    }
    // Connect to the running local node
    let rpc_client = RpcClient::from_url("ws://127.0.0.1:9944").await?;
    let rpc = LegacyRpcMethods::<PolkadotConfig>::new(rpc_client.clone());
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client).await?;

    println!(
        "{:<10} {:<12} {:<14} {:<12}",
        "Block#", "Extrinsics", "Size(bytes)", "Timestamp(UTC)"
    );
    println!("{}", "-".repeat(52));

    let mut total_extrinsics: usize = 0;
    let mut total_bytes: usize = 0;
    let mut first_ts: Option<u64> = None;
    let mut last_ts: Option<u64> = None;

    for block_number in start_block..=end_block {
        // This will resolve hash for this block number
        let block_hash = rpc
            .chain_get_block_hash(Some(block_number.into()))
            .await?
            .ok_or_else(|| format!("Block {} not found", block_number))?;

        // Fetch the raw block information for size calculation
        let block_details = rpc
            .chain_get_block(Some(block_hash))
            .await?
            .ok_or_else(|| format!("Something is wrong, Block details for {} not found", block_number))?;

        let extrinsic_count = block_details.block.extrinsics.len();
        let header_size = block_details.block.header.encode().len();
        let extrinsics_size: usize = block_details
            .block
            .extrinsics
            .iter()
            .map(|e| e.0.len())
            .sum();
        let outer_prefix = Compact(extrinsic_count as u32).encode().len();
        let block_size = header_size + outer_prefix + extrinsics_size;

        // This will decoded block for timestamp extrinsic
        let block = api.blocks().at(block_hash).await?;
        let extrinsics = block.extrinsics().await?;

        let mut ts_secs: Option<u64> = None;
        for ext in extrinsics.iter() {
            if let Ok(Some(ts)) =
                ext.as_extrinsic::<node_runtime::timestamp::calls::types::Set>()
            {
                ts_secs = Some(ts.now / 1000);
                break;
            }
        }

        let ts_str = match ts_secs {
            Some(secs) => {
                let h = (secs % 86400) / 3600;
                let m = (secs % 3600) / 60;
                let s = secs % 60;
                format!("{:02}:{:02}:{:02}", h, m, s)
            }
            None => "n/a".to_string(),
        };

        println!(
            "{:<10} {:<12} {:<14} {:<12}",
            block_number, extrinsic_count, block_size, ts_str
        );

        total_extrinsics += extrinsic_count;
        total_bytes += block_size;

        if first_ts.is_none() {
            first_ts = ts_secs;
        }
        last_ts = ts_secs;
    }

    // This will print the summary
    println!("{}", "=".repeat(52));
    println!("{:<10} {:<12} {:<14}", "TOTAL", total_extrinsics, total_bytes);

    let duration_str = match (first_ts, last_ts) {
        (Some(first), Some(last)) if last >= first => {
            format!("{} seconds", last - first)
        }
        (Some(first), Some(last)) => format!("{} seconds", first - last),
        _ => "n/a".to_string(),
    };
    println!("Time span (first to last block): {}", duration_str);

    Ok(())
}

