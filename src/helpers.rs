use std::error::Error;

use subxt::{OnlineClient, PolkadotConfig};
use subxt::dynamic::Value;
use subxt::utils::AccountId32;

use subxt_signer::sr25519::Keypair as Sr25519Keypair;
use subxt_signer::ecdsa::Keypair as EcdsaKeypair;
use futures::StreamExt;
use subxt::tx::TxStatus;
use subxt::ext::scale_value::Composite;
use sp_core::hashing::blake2_256;
use subxt::tx::Signer as SignerT;
use subxt::tx::Signer as SubxtSigner;


//This is metadata file specific to my running node and generated using command: subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale
#[subxt::subxt(runtime_metadata_path = "solochain_metadata.scale")]     

pub mod polkadot_testnet {}

//Helper function
pub fn dest_multiaddress_id(dest: &AccountId32) -> subxt::dynamic::Value {
    let dest_bytes: &[u8] = dest.as_ref();
    subxt::dynamic::Value::variant(
        "Id",
        Composite::unnamed(vec![subxt::dynamic::Value::from_bytes(dest_bytes.to_vec())]),
    )
}

//Helper function to generate account ID for sr
pub fn sr25519_account_id(sr: &Sr25519Keypair) -> AccountId32 {
    sr.public_key().into()
}

//Helper function to generate account ID for ecdsa
pub fn ecdsa_account_id(ec: &EcdsaKeypair) -> AccountId32 {
    let pk = ec.public_key();
    let pk33: &[u8] = pk.as_ref();
    blake2_256(pk33).into()
}

// The function to fund the account, will wait for block finalisation so will take more time
pub async fn fund_account<S>(
    api: &OnlineClient<PolkadotConfig>,
    from: &S,      
    to: &AccountId32,   
    fund_amount: u128,        
) -> Result<(), Box<dyn std::error::Error>> 
where
    S: SignerT<PolkadotConfig>, 
{
    let tx = subxt::dynamic::tx(
        "Balances",
        "transfer_allow_death",
        vec![
            dest_multiaddress_id(to),
            subxt::dynamic::Value::u128(fund_amount), 
        ],
    );

    let signed = api.tx().create_signed(&tx, from, Default::default()).await?;
    let mut progress = signed.submit_and_watch().await?;

    while let Some(status) = progress.next().await {
       match status? {
            TxStatus::InFinalizedBlock(_) => break,
            TxStatus::Error { message }
            | TxStatus::Invalid { message }
            | TxStatus::Dropped { message } => return Err(message.into()),
            _ => {}
        }
    }
    Ok(())
}

// A function to transfer the amount. This function will sign the extrinsic and send it to the blockchain. Will not wait for succesful block finalisation
// So can be used for performance evaluation.
pub async fn transfer_funds<S>(
    api: &OnlineClient<PolkadotConfig>,
    signer: &S,                 
    dest: &AccountId32,
    amount: u128,
) -> Result<(), Box<dyn std::error::Error>>
where
    S: SubxtSigner<PolkadotConfig>,
{
    let tx = subxt::dynamic::tx(
        "Balances",
        "transfer_allow_death",
        vec![
            dest_multiaddress_id(dest),
            Value::u128(amount),
        ],
    );

 
    let signed = api
        .tx()
        .create_signed(&tx, signer, Default::default())
        .await?;

    signed.submit().await?;

    Ok(())
}

pub async fn free_balance(
    api: &OnlineClient<PolkadotConfig>,
    label: &str,
    account: &AccountId32,
) -> Result<(), Box<dyn std::error::Error>> {
    const PAS_UNITS: u128 = 10_000_000_000;

    let storage = api.storage().at_latest().await?;

    let addr = polkadot_testnet::storage()
        .system()
        .account();

    let account_info = storage
        .fetch(&addr, (account.clone(),))
        .await?;

    let info = account_info.decode()?;

    println!(
        "{} Free Balance: {} ({} PAS)",
        label,
        info.data.free,
        info.data.free as f64 / PAS_UNITS as f64
    );

    Ok(())
}
