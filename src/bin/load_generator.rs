// This code generate load (transactions, amount transfers) to test the Blockchain performance
// How to run this: for sr25519, ecdsa and ML-DSA (Dilithium), each ML-DSA parameter set as its own run
// cargo run --release --bin load_generator sr
// cargo run --release --bin load_generator ecdsa
// cargo run --release --bin load_generator mldsa44
// cargo run --release --bin load_generator mldsa65
// cargo run --release --bin load_generator mldsa87
//
// Every run does num_transactions (1000) transfers. The ML-DSA parameter set is decided by the subxt +
// polkadot-sdk branch this binary is built against (same DilithiumKeypair / MultiSignature::Dilithium code
// for all three). 

// The variable num_transactions can be adjusted deopending on how many number of transfer transactions you want to generate

#![allow(unused_imports)]
#![allow(dead_code)]

use std::time::{Duration, Instant};
use std::env;
use std::error::Error;
use subxt::config::Header;
use subxt::{OnlineClient, PolkadotConfig};
use subxt::backend::rpc::RpcClient;
use subxt::tx::Signer as SubxtSigner;
use subxt::ext::codec::Encode;

use std::str::FromStr;
use subxt::utils::AccountId32;
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use subxt_signer::SecretUri;
use sp_core::crypto::Ss58Codec;


use subxt_myclient_blockstat::helpers::*;
use rand::RngCore;
use subxt_signer::dilithium::Keypair as DilithiumKeypair;



// ML-DSA parameter sets, FIPS 204 sizes in bytes: (CLI name, label, signature, public key)
const MLDSA_SETS: [(&str, &str, usize, usize); 3] = [
    ("mldsa44", "ML-DSA-44", 2420, 1312),
    ("mldsa65", "ML-DSA-65", 3309, 1952),
    ("mldsa87", "ML-DSA-87", 4627, 2592),
];

// Signs a probe message through the Signer impl and compares the SCALE-encoded size of the resulting
// MultiSignature (1 variant byte + signature + public key) with the FIPS 204 sizes above.
fn detect_mldsa_build() -> Option<&'static str> {
    let probe = DilithiumKeypair::from_seed([7u8; 32]);
    let sig = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::sign(&probe, b"parameter-set-probe");
    let encoded_len = sig.encode().len() as i64;
    for (_, label, sig_len, pk_len) in MLDSA_SETS {
        // +-8 bytes of slack, in case the fork length-prefixes the byte arrays
        if (encoded_len - (1 + sig_len + pk_len) as i64).abs() <= 8 {
            return Some(label);
        }
    }
    None
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run --release --bin load_generator <choice>");
        eprintln!("Choices: sr ecdsa mldsa44 mldsa65 mldsa87");
        std::process::exit(1);
    }
    let choice = &args[1];


    if let Some((_, label, _, _)) = MLDSA_SETS.iter().find(|s| s.0 == choice.as_str()) {
        match detect_mldsa_build() {
            Some(built) if built == *label => println!("Build check OK: this binary is {}", built),
            Some(built) => {
                eprintln!("You asked for {} but this binary is built against {}. Build with the matching subxt / polkadot-sdk branch.", label, built);
                std::process::exit(1);
            }
            None => eprintln!("Warning: could not identify the ML-DSA set of this build, continuing as {}", label),
        }
    }
    let url = "ws://127.0.0.1:9944";

// 1. Connect to node, this snippet will check if a node is running and can be connected 

    let rpc_client = RpcClient::from_url(url).await?;
    let api = OnlineClient::<PolkadotConfig>::from_rpc_client(rpc_client.clone()).await?;

    println!("Connected to node");

    
// 2. Getting started, number of transactions to be tested, Create Alice's account so that ranfomly generated accounts can be funded from this account

    let num_transactions = 1000;   //Number of transactions to be tested, change this number as per the load factor you want to generate
    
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
        "mldsa44" | "mldsa65" | "mldsa87" => {
                // with "mldsa44" / "mldsa65" / "mldsa87" switch, this section will run
                let label = MLDSA_SETS.iter().find(|s| s.0 == choice.as_str()).map(|s| s.1).unwrap();

                // This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
                let mut dil_keypairs: Vec<DilithiumKeypair> = Vec::with_capacity(num_transactions);
                for i1 in 0..num_transactions {
                    let mut seed32_random1 = [0u8; 32];
                    rng.fill_bytes(&mut seed32_random1);
                    let dil = DilithiumKeypair::from_seed(seed32_random1);
                    // AccountId32 comes from the Signer impl, the same one that fills the sender field of the extrinsic
                    let dil_sender: AccountId32 = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::account_id(&dil);
                    dil_keypairs.push(dil);
                    println!("funding {}...", label);
                    println!("The fund in Alice's main account");
                    free_balance(&api, "Alice Main Account", &alice_account).await?;
                    fund_account(&api, &alice, &dil_sender, 1_000_000_000_000).await?;
                    println!("funding {} OK loop {}", label, i1);
                    println!("After funding the account balance of {} {} is:", label, dil_sender);
                    free_balance(&api, &format!("{} Account", label), &dil_sender).await?;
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
                    let dil_rec = DilithiumKeypair::from_seed(seed32_random2);
                    let dil_receiver: AccountId32 = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::account_id(&dil_rec);
                    println!("Transfering using {}, loop number: {}", label, i2);
                    let dil_sender: AccountId32 = <DilithiumKeypair as SubxtSigner<PolkadotConfig>>::account_id(&dil_keypairs[i2]);
                    println!("The sender {} balance is", dil_sender);
                    free_balance(&api, &format!("{} Sender", label), &dil_sender).await?;
                    transfer_funds(&api, &dil_keypairs[i2], &dil_receiver, amount1).await?;
                    println!("The sender After  balance is:");
                    free_balance(&api, &format!("{} After Sender", label), &dil_sender).await?;
                }

                // Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored
                // The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
                let duration = start.elapsed();
                println!("Time taken (seconds) to run {} {} transfers: {:?}", num_transactions, label, duration.as_secs_f64());
                let block_end = api.blocks().at_latest().await?;
                let header_end = block_end.header();
                println!("The transactions under investigation occurred between block number (may not be exact but very near to these) {} to block number {}", header_start.number+3, header_end.number+3);
                println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref()));
        }
        _ => eprintln!("Invalid choice: {}", choice),
      }

    Ok(())  
}
