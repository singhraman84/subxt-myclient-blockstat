// This code can be run in a seperate terminal and will keep printing the number of extrinsics, blocksize in bytes and a timestamp for each finalised block added to a currently running local chain
// To run this file:
// cargo run --bin block_running_stat

use subxt::backend::{legacy::LegacyRpcMethods, rpc::RpcClient};
use subxt::{OnlineClient, PolkadotConfig};
use parity_scale_codec::{Compact, Encode};

#[subxt::subxt(runtime_metadata_path = "solochain_metadata.scale")]
pub mod node_runtime {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc_client = RpcClient::from_url("ws://127.0.0.1:9944").await?;
    let rpc = LegacyRpcMethods::<PolkadotConfig>::new(rpc_client.clone());
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client).await?;

    println!("{:<10} {:<12} {:<14} {:<12}", "Block#", "Extrinsics", "Size(bytes)", "Timestamp");
    println!("{}", "-".repeat(52));

    let mut block_sub = api.blocks().subscribe_finalized().await?;

    while let Some(block) = block_sub.next().await {
        let block = block?;
        let block_number = block.number();
        let block_hash = block.hash();

        // Fetch the raw block via RPC. This will give us extrinsic bytes for size calculation
        let block_details = rpc.chain_get_block(Some(block_hash)).await?;
        let (extrinsic_count, block_size) = match block_details {
        	Some(details) => {
        		let count = details.block.extrinsics.len();

        // This will give header encoded size
        let header_size = details.block.header.encode().len();

        // This will give extrinsics encoded size
        let extrinsics_size: usize = details.block.extrinsics.iter().map(|e| e.0.len()).sum();

        let outer_prefix = Compact(count as u32).encode().len();

        let total = header_size + outer_prefix + extrinsics_size;
        (count, total)
    }
    None => (0, 0),
};

        // Fetch the timestamp from extrinsic[0] UTC
        let extrinsics = block.extrinsics().await?;
        let mut ts_str = "n/a".to_string();
        for ext in extrinsics.iter() {
            if let Ok(Some(ts)) = ext.as_extrinsic::<node_runtime::timestamp::calls::types::Set>()
            {
                let secs = ts.now / 1000;
                let h = (secs % 86400) / 3600;
                let m = (secs % 3600) / 60;
                let s = secs % 60;
                ts_str = format!("{:02}:{:02}:{:02}", h, m, s);
                break;
            }
        }

        println!(
            "{:<10} {:<12} {:<14} {:<12}",
            block_number, extrinsic_count, block_size, ts_str
        );
    }

    Ok(())
}
