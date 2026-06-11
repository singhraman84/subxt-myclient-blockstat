// This code generate load (transactions, amount transfers) to test the Blockchain performance
// How to run this: for sr25519, ecdsa, falcon512 and falcon1024 signers
// cargo run --bin load_generator sr 
// cargo run --bin load_generator ecdsa 
// cargo run --bin load_generator falcon512 
// cargo run --bin load_generator falcon1024  
// The variable num_transactions can be adjusted deopending on how many number of transfer transactions you want to generate

#![allow(unused_imports)]
#![allow(dead_code)]

use std::time::Instant;
use std::env;
use std::error::Error;
use subxt::config::Header;
use subxt::{OnlineClient, PolkadotConfig};
use subxt::backend::rpc::RpcClient;

use std::str::FromStr;
use subxt::utils::AccountId32;
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use subxt_signer::SecretUri;
use sp_core::crypto::Ss58Codec;


use subxt_myclient_blockstat::helpers::*;
use subxt_signer::falcon512::Falcon512Signer;
use subxt_signer::falcon1024::Falcon1024Signer;
use rand::RngCore;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let choice = &args[1];
    let url = "ws://127.0.0.1:9944";

// 1. Connect to node, this snippet will check if a node is running and can be connected 

    let rpc_client = RpcClient::from_url(url).await?;
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client.clone()).await?;

    println!("Connected to node");

    
// 2. Getting started, number of transactions to be tested, Create Alice's account so that ranfomly generated accounts can be funded from this account

    let num_transactions = 1000;   //Number of transactions to be tested, change this number as per the load factor you wabt to generate
    
    let alice = Sr25519Keypair::from_uri(&SecretUri::from_str("//Alice")?)?;
    let alice_account: AccountId32 = alice.public_key().into();
    let mut amount1 = 1_000_000_000;
    let mut rng = rand::thread_rng();
    
    
    match choice.as_str() {
        "sr" => {
            	// with "sr" switch, this section will run
            	
            	// This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
            	let mut sr_keypairs: Vec<Sr25519Keypair> = Vec::with_capacity(num_transactions);
            	for i1 in 0..num_transactions {
            		let mut seed32_random1 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random1);
            		let sr = Sr25519Keypair::from_secret_key(seed32_random1)?;
    			let sr_sender = sr25519_account_id(&sr);
    			sr_keypairs.push(sr);
            		println!("funding sr...");
            		println!("The fund in Alice's main account");
            		free_balance(&api, "Alice Main Account", &alice_account).await?;
    			fund_account(&api, &alice, &sr_sender,1_000_000_000_000).await?;
    			println!("funding sr OK loop {}", i1);
    			println!("After funding the account balance of SR {} is:",sr_sender);
            		free_balance(&api, "SR Account", &sr_sender).await?;
    		}
    		
    		// This code block print the starting block number and hash to keep track on from where test transfers starts
    		let block_start = api.blocks().at_latest().await?;
  		let header_start = block_start.header();
                println!("📦 Block number: {}", header_start.number);
                println!("🔗 Block hash: 0x{}", hex::encode(block_start.hash().as_ref()));
    		
    		// This code block will transfer amount from individual sender accounts to individual receiver account. Block stats will be computed/checked in this block
    		let start = Instant::now();
    		for i2 in 0..num_transactions {
    		        let mut seed32_random2 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random2);
    		        let sr_rec = Sr25519Keypair::from_secret_key(seed32_random2)?;
    			let sr_receiver = sr25519_account_id(&sr_rec);
  			println!("Transfering using SR DSA, loop number: {}", i2);
  			let sr_sender = sr25519_account_id(&sr_keypairs[i2]);
  			println!("The sender {} balance is", sr_sender);
  			free_balance(&api, "SR Sender", &sr_sender).await?;
  			transfer_funds(&api, &sr_keypairs[i2], &sr_receiver,amount1).await?;
  			println!("The sender After  balance is:");
  			free_balance(&api, "SR After Sender", &sr_sender).await?;
		}
		
		// Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored 
		// The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
		let duration = start.elapsed();
                println!("Time taken (seconds) to run {} transfers: {:?}", num_transactions, duration.as_secs_f64());
		let block_end = api.blocks().at_latest().await?;
  		let header_end = block_end.header();
		println!("The transactions under investigation occurred between block number {} to block number {}", header_start.number+3, header_end.number+3);
		println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref()));
        }
        "ecdsa" => {
            	// with "ecdsa" switch, this section will run
            	
            	// This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
            	let mut ec_keypairs: Vec<EcdsaKeypair> = Vec::with_capacity(num_transactions);
            	for i1 in 0..num_transactions {
            		let mut seed32_random1 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random1);
            		let ec = EcdsaKeypair::from_secret_key(seed32_random1)?;
    			let ec_sender = ecdsa_account_id(&ec);
    			ec_keypairs.push(ec);
            		println!("funding EC...");
            		println!("The fund in Alice's main account");
            		free_balance(&api, "Alice Main Account", &alice_account).await?;
    			fund_account(&api, &alice, &ec_sender,1_000_000_000_000).await?;
    			println!("funding EC OK loop {}", i1);
    			println!("After funding the account balance of EC {} is:",ec_sender);
            		free_balance(&api, "EC Account", &ec_sender).await?;
    		}
    		
    		// This code block print the starting block number and hash to keep track on from where test transfers starts
    		let block_start = api.blocks().at_latest().await?;
  		let header_start = block_start.header();
                println!("📦 Block number: {}", header_start.number);
                println!("🔗 Block hash: 0x{}", hex::encode(block_start.hash().as_ref()));;

    		// This code block will transfer amount from individual sender accounts to individual receiver account. Block stats will be computed/checked in this block
    		let start = Instant::now();
    		for i2 in 0..num_transactions {
    		        let mut seed32_random2 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random2);
    		        let ec_rec = EcdsaKeypair::from_secret_key(seed32_random2)?;
    			let ec_receiver = ecdsa_account_id(&ec_rec);
  			println!("Transfering using EC DSA, loop number: {}", i2);
  			let ec_sender = ecdsa_account_id(&ec_keypairs[i2]);
  			println!("The sender {} balance is", ec_sender);
  			free_balance(&api, "EC Sender", &ec_sender).await?;
  			transfer_funds(&api, &ec_keypairs[i2], &ec_receiver,amount1).await?;
  			println!("The sender After  balance is:");
  			free_balance(&api, "EC After Sender", &ec_sender).await?;
		}
		
		// Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored 
		// The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
		let duration = start.elapsed();
                println!("Time taken (seconds) to run {} transfers: {:?}", num_transactions, duration.as_secs_f64());
	        let block_end = api.blocks().at_latest().await?;
  		let header_end = block_end.header();
		println!("The transactions under investigation occurred between block number {} to block number {}", header_start.number+3, header_end.number+3);
		println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref()));	   	
        }
        "falcon512" => {
                // with "falcon512" switch, this section will run
            	
            	// This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
                let mut fal512_keypairs: Vec<Falcon512Signer> = Vec::with_capacity(num_transactions);
            	for i1 in 0..num_transactions {
            		let mut seed32_random1 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random1);
            		let fal512 = Falcon512Signer::from_seed(seed32_random1);
    			let fal512_sender = fal512.account_id();
    		        let fal512_sender: AccountId32 = fal512.account_id().into();
    			fal512_keypairs.push(fal512);
            		println!("funding Fal512...");
            		println!("The fund in Alice's main account");
            		free_balance(&api, "Alice Main Account", &alice_account).await?;
    			fund_account(&api, &alice, &fal512_sender,1_000_000_000_000).await?;
    			println!("funding FAL512 OK loop {}", i1);
    			println!("After funding the account balance of Fal512 {} is:",fal512_sender);
            		free_balance(&api, "Fal512 Account", &fal512_sender).await?;
    		}
                
                // This code block print the starting block number and hash to keep track on from where test transfers starts
                let block_start = api.blocks().at_latest().await?;
  		let header_start = block_start.header();
                println!("📦 Block number: {}", header_start.number);
                println!("🔗 Block hash: 0x{}", hex::encode(block_start.hash().as_ref()));
                
                // This code block will transfer amount from individual sender accounts to individual receiver account. Block stats will be computed/checked in this block
                let start = Instant::now();
                for i2 in 0..num_transactions {
    		        let mut seed32_random2 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random2);
    		        let fal512_rec = Falcon512Signer::from_seed(seed32_random2);
    		        let fal512_receiver = fal512_rec.account_id();
    		        let fal512_receiver: AccountId32 = fal512_rec.account_id().into();
  			println!("Transfering using Fal512 DSA, loop number: {}", i2);
  			let fal512_sender = (&fal512_keypairs[i2]).account_id();
  			let fal512_sender: AccountId32 = (&fal512_keypairs[i2]).account_id().into();
  			println!("The sender {} balance is", fal512_sender);
  			free_balance(&api, "FAL512 Sender", &fal512_sender).await?;
  			transfer_funds(&api, &fal512_keypairs[i2], &fal512_receiver,amount1).await?;
  			println!("The sender After  balance is:");
  			free_balance(&api, "Fal512 After Sender", &fal512_sender).await?;
		}
		
		// Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored 
		// The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
		let duration = start.elapsed();
                println!("Time taken (seconds) to run {} transfers: {:?}", num_transactions, duration.as_secs_f64());
		let block_end = api.blocks().at_latest().await?;
  		let header_end = block_end.header();
		println!("The transactions under investigation occurred between block number {} to block number {}", header_start.number+3, header_end.number+3);
		println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref()));  
 
        }
        "falcon1024" => { 
            	// with "falcon1024" switch, this section will run
            	
            	// This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
            	let mut fal1024_keypairs: Vec<Falcon1024Signer> = Vec::with_capacity(num_transactions);
            	for i1 in 0..num_transactions {
            		let mut seed32_random1 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random1);
            		let fal1024 = Falcon1024Signer::from_seed(seed32_random1);
    			let fal1024_sender = fal1024.account_id();
    		        let fal1024_sender: AccountId32 = fal1024.account_id().into();
    			fal1024_keypairs.push(fal1024);
            		println!("funding Fal1024...");
            		println!("The fund in Alice's main account");
            		free_balance(&api, "Alice Main Account", &alice_account).await?;
    			fund_account(&api, &alice, &fal1024_sender,1_000_000_000_000).await?;
    			println!("funding FAL1024 OK loop {}", i1);
    			println!("After funding the account balance of Fal1024 {} is:",fal1024_sender);
            		free_balance(&api, "Fal1024 Account", &fal1024_sender).await?;
    		}
                
                // This code block print the starting block number and hash to keep track on from where test transfers starts
                let block_start = api.blocks().at_latest().await?;
  		let header_start = block_start.header();
                println!("📦 Block number: {}", header_start.number);
                println!("🔗 Block hash: 0x{}", hex::encode(block_start.hash().as_ref()));
                
                // This code block will transfer amount from individual sender accounts to individual receiver account. Block stats will be computed/checked in this block
                let start = Instant::now();
                for i2 in 0..num_transactions {
    		        let mut seed32_random2 = [0u8; 32];
    			rng.fill_bytes(&mut seed32_random2);
    		        let fal1024_rec = Falcon1024Signer::from_seed(seed32_random2);
    		        let fal1024_receiver = fal1024_rec.account_id();
    		        let fal1024_receiver: AccountId32 = fal1024_rec.account_id().into();
  			println!("Transfering using Fal1024 DSA, loop number: {}", i2);
  			let fal1024_sender = (&fal1024_keypairs[i2]).account_id();
  			let fal1024_sender: AccountId32 = (&fal1024_keypairs[i2]).account_id().into();
  			println!("The sender {} balance is", fal1024_sender);
  			free_balance(&api, "FAL1024 Sender", &fal1024_sender).await?;
  			transfer_funds(&api, &fal1024_keypairs[i2], &fal1024_receiver,amount1).await?;
  			println!("The sender After  balance is:");
  			free_balance(&api, "Fal1024 After Sender", &fal1024_sender).await?;
		}
		
		// Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored 
		// The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
		let duration = start.elapsed();
                println!("Time taken (seconds) to run {} transfers: {:?}", num_transactions, duration.as_secs_f64());
		let block_end = api.blocks().at_latest().await?;
  		let header_end = block_end.header();
		println!("The transactions under investigation occurred between block number (may not be exact but very near to these) {} to block number {}", header_start.number+3, header_end.number+3);
		println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref())); 
        }
        _ => eprintln!("Invalid choice: {}", choice),
      }

    Ok(())  
}
