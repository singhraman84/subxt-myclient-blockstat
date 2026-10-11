// This code generate load (transactions, amount transfers) to test the Blockchain performance
// How to run this: for sr25519 and ecdsa signers
// cargo run --bin load_generator sr 
// cargo run --bin load_generator ecdsa 
//
// SLH-DSA (all 12 FIPS 205 variants). Use --release: SLH-DSA is very slow in debug builds.
// cargo run --release --bin load_generator slh-sha2-128s
// cargo run --release --bin load_generator slh-shake-256f
// Choices: slh-sha2-128s slh-sha2-128f slh-sha2-192s slh-sha2-192f slh-sha2-256s slh-sha2-256f
//          slh-shake-128s slh-shake-128f slh-shake-192s slh-shake-192f slh-shake-256s slh-shake-256f
//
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

use std::str::FromStr;
use subxt::utils::AccountId32;
use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use subxt_signer::SecretUri;
use sp_core::crypto::Ss58Codec;


use subxt_myclient_blockstat::helpers::*;
use rand::RngCore;

use subxt_signer::slh_dsa_sha2_128s::SlhDsaSha2128sSigner;
use subxt_signer::slh_dsa_sha2_128f::SlhDsaSha2128fSigner;
use subxt_signer::slh_dsa_sha2_192s::SlhDsaSha2192sSigner;
use subxt_signer::slh_dsa_sha2_192f::SlhDsaSha2192fSigner;
use subxt_signer::slh_dsa_sha2_256s::SlhDsaSha2256sSigner;
use subxt_signer::slh_dsa_sha2_256f::SlhDsaSha2256fSigner;
use subxt_signer::slh_dsa_shake_128s::SlhDsaShake128sSigner;
use subxt_signer::slh_dsa_shake_128f::SlhDsaShake128fSigner;
use subxt_signer::slh_dsa_shake_192s::SlhDsaShake192sSigner;
use subxt_signer::slh_dsa_shake_192f::SlhDsaShake192fSigner;
use subxt_signer::slh_dsa_shake_256s::SlhDsaShake256sSigner;
use subxt_signer::slh_dsa_shake_256f::SlhDsaShake256fSigner;



// from_seed / account_id are inherent methods on each SLH-DSA signer (not part of a shared
// trait), this trait gives them one uniform interface.
trait SlhVariant: SubxtSigner<PolkadotConfig> + Sized {
    /// CLI name, e.g. "slh-sha2-128s"
    const NAME: &'static str;
    /// Deterministic keypair generation from a 32-byte seed.
    fn new(seed: [u8; 32]) -> Self;
    /// AccountId32 = blake2_256(public key)
    fn account(&self) -> AccountId32;
}


macro_rules! slh_variants {
    ($($ty:ty => $name:literal),* $(,)?) => {
        $(
            impl SlhVariant for $ty {
                const NAME: &'static str = $name;
                fn new(seed: [u8; 32]) -> Self {
                    <$ty>::from_seed(seed)
                }
                fn account(&self) -> AccountId32 {
                    <$ty>::account_id(self)
                }
            }
        )*

        const SLH_NAMES: &[&str] = &[$($name),*];

        /// Runs the load test for the SLH-DSA variant called `name`.
        /// Returns Ok(false) if no variant has that name.
        async fn run_slh_by_name(
            name: &str,
            api: &OnlineClient<PolkadotConfig>,
            alice: &Sr25519Keypair,
            alice_account: &AccountId32,
            num_transactions: usize,
            amount: u128,
        ) -> Result<bool, Box<dyn Error>> {
            $(
                if name == $name {
                    run_slh::<$ty>(api, alice, alice_account, num_transactions, amount).await?;
                    return Ok(true);
                }
            )*
            Ok(false)
        }
    };
}

slh_variants! {
    SlhDsaSha2128sSigner  => "slh-sha2-128s",
    SlhDsaSha2128fSigner  => "slh-sha2-128f",
    SlhDsaSha2192sSigner  => "slh-sha2-192s",
    SlhDsaSha2192fSigner  => "slh-sha2-192f",
    SlhDsaSha2256sSigner  => "slh-sha2-256s",
    SlhDsaSha2256fSigner  => "slh-sha2-256f",
    SlhDsaShake128sSigner => "slh-shake-128s",
    SlhDsaShake128fSigner => "slh-shake-128f",
    SlhDsaShake192sSigner => "slh-shake-192s",
    SlhDsaShake192fSigner => "slh-shake-192f",
    SlhDsaShake256sSigner => "slh-shake-256s",
    SlhDsaShake256fSigner => "slh-shake-256f",
}

/// Two phases as the sr / ecdsa, for any SLH-DSA variant `S`:
///   1. create num_transactions random sender accounts, Alice funds each of them
///   2. every sender transfers `amount` to its own freshly generated random receiver
async fn run_slh<S: SlhVariant>(
    api: &OnlineClient<PolkadotConfig>,
    alice: &Sr25519Keypair,
    alice_account: &AccountId32,
    num_transactions: usize,
    amount: u128,
) -> Result<(), Box<dyn Error>> {
    let label = S::NAME.to_uppercase(); // e.g. "SLH-SHA2-128S"
    let mut rng = rand::thread_rng();

    // This code block will generate random accounts which will transfer money to individual receivers. Alice will fund these random sender accounts
    let mut keypairs: Vec<S> = Vec::with_capacity(num_transactions);
    for i1 in 0..num_transactions {
        let mut seed32_random1 = [0u8; 32];
        rng.fill_bytes(&mut seed32_random1);
        let signer = S::new(seed32_random1);
        let sender = signer.account();
        keypairs.push(signer);
        println!("funding {label}...");
        println!("The fund in Alice's main account");
        free_balance(api, "Alice Main Account", alice_account).await?;
        fund_account(api, alice, &sender, 1_000_000_000_000).await?;
        println!("funding {label} OK loop {i1}");
        println!("After funding the account balance of {label} {sender} is:");
        free_balance(api, &format!("{label} Account"), &sender).await?;
    }

    // This code block print the starting block number and hash to keep track on from where test transfers starts
    let block_start = api.blocks().at_latest().await?;
    let header_start = block_start.header();
    println!("📦 Block number: {}", header_start.number);
    println!("🔗 Block hash: 0x{}", hex::encode(block_start.hash().as_ref()));

    // This code block will transfer amount from individual sender accounts to individual receiver account. Block stats will be computed/checked in this block
    let start = Instant::now();
    // As in the other arms, the receiver key is generated INSIDE the timed loop. SLH-DSA keygen is
    // slow (up to ~0.1 s for the "s" sets), so its total is tracked and printed separately below.
    let mut receiver_keygen_total = Duration::ZERO;
    for i2 in 0..num_transactions {
        let mut seed32_random2 = [0u8; 32];
        rng.fill_bytes(&mut seed32_random2);
        let t_keygen = Instant::now();
        let receiver_signer = S::new(seed32_random2);
        receiver_keygen_total += t_keygen.elapsed();
        let receiver = receiver_signer.account();
        println!("Transfering using {label}, loop number: {i2}");
        let sender = keypairs[i2].account();
        println!("The sender {sender} balance is");
        free_balance(api, &format!("{label} Sender"), &sender).await?;
        transfer_funds(api, &keypairs[i2], &receiver, amount).await?;
        println!("The sender After  balance is:");
        free_balance(api, &format!("{label} After Sender"), &sender).await?;
    }

    // Computing time taken to transfer amounts and print Blocchain's block detail to identify where all transfer information is stored
    // The transactions stored are near to these block numbers and may not be exact (however offset by 3 to keep as near as possible), need to find exact block numbers from web browser client
    let duration = start.elapsed();
    println!("Time taken (seconds) to run {} transfers: {:?}", num_transactions, duration.as_secs_f64());
    println!("  of which receiver keygen (seconds): {:?}", receiver_keygen_total.as_secs_f64());
    let block_end = api.blocks().at_latest().await?;
    let header_end = block_end.header();
    println!("The transactions under investigation occurred between block number {} to block number {}", header_start.number+3, header_end.number+3);
    println!("And the block hashes of start and end blocks are {} and {}", hex::encode(block_start.hash().as_ref()), hex::encode(block_end.hash().as_ref()));

    Ok(())
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run --release --bin load_generator <choice>");
        eprintln!("Choices: sr ecdsa {}", SLH_NAMES.join(" "));
        std::process::exit(1);
    }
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
        // Anything else: try the 12 SLH-DSA variants (slh-sha2-128s ... slh-shake-256f)
        other => {
            let found = run_slh_by_name(other, &api, &alice, &alice_account, num_transactions, amount1).await?;
            if !found {
                eprintln!("Invalid choice: {}", other);
                eprintln!("Choices: sr ecdsa {}", SLH_NAMES.join(" "));
            }
        }
      }

    Ok(())  
}
