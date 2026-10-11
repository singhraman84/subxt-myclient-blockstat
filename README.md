# Subxt Client (for benchmarking)
This is a small Rust client built using Subxt to interact with a Substrate-based chain. The main goal of this project is to measure different aspects of transaction performance.

Contact: Raman Singh, Raman.Singh@ieee.org or Raman.Singh@uws.ac.uk

## ⚡ Quickstart
This repo is part of a four-component experiment. Component 1 is Polkadot-sdk, which is a modular blockchain development framework for building scalable, interoperable, and customizable Web3 networks powered by Substrate and Polkadot. I have modified this framework to add the SLH DSA. The second component is Polkadot-sdk-solochain-template. It is a starter template in the Polkadot SDK for building an independent, standalone blockchain (solochain) with customizable runtime logic, networking, and consensus features. I have added the all variants of in the solochain template, which is available as a repo Polkadot-sdk-solochain-template-slhdsa (https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa). The solochain template is used to run the Blockchain node using the modified Polkadot-sdk. 
The third component is the Subxt library, which is a Rust library for interacting with Substrate- and Polkadot-based blockchains through type-safe APIs, enabling developers to query chain data and submit transactions programmatically. The SLH-DSAsigner is added in addition to Dilithium, ecdsa and sr25519. The repo is available at (https://github.com/singhraman84/subxt). Finally, the fourth component is a custom client written to use the modified Subxt library and can interact with the node created by the modified solochain template. The custom subxt client can be found at (https://github.com/singhraman84/subxt-myclient-slhdsa). 

Subxt-myclient-slhdsa/Subxt-myclient-blockstat --------------> Subxt -------------> polkadot-sdk-solochain-template-slhdsa ------------> Polkadot-sdk-slhdsa (branch = main)

** Branches:**
- main: With Falcon (FN-DSA) 
- Subxt-myclient-blockstat-slhdsa: With Sphincs+ (all 12 variants of SLH-DSA)

## Experiment Summary and How to Run

The main aim of the experiment is to investigate the usage of all variants of SLH DSA in the Substrate Blockchain. The User accounts are created who can use available DSA algorithms, for example, sr25519, ecdsa, ML-DSA, Falcon and SLH-DSA. Initially, these accounts are created with no balance, and an amount is transferred from Alice's account. After that, each user account transferred a nominal amount back to Alice. All these transactions are signed using relevant DSA algorithms. 

## How to Run
**Step 1: Run the Blockchain node using the modified Solochain node**
Clone the polkadot-sdk-solochain-template-slhdsa repo and run the commands:

- **Clone the repo:**
https://github.com/singhraman84/polkadot-sdk-solochain-template-slhdsa

- **Build:**
cargo build --release

- **Run the node:**
./target/release/solochain-template-node --dev

There is no need to clone polkadot-sdk because the solochain-template will access the required dependency from GitHub directly. 

**Step 2: Explore the running node data using Polkadot.js.org**
Open a web browser and browse the website: https://polkadot.js.org/apps. Now configure the custom endpoint with 127.0.0.1:9944, which will read the local node's metadata and display all statistics, including blocks, inside the browser for easy viewing and navigation. 

- Navigate to Polkadot/Substrate Portal in your web browser.
- Click the Network Selector dropdown in the top-left corner.
- Scroll down to the Development section.
- Select Local Node (ws://127.0.0.1:9944) and click Switch.

Also, because we have made changes in sp-core, we will need to tell the UI how to decode them:

- In the top navigation bar, go to Settings > Developer.
- Paste your Solochain’s custom JSON types (as given below) into the text area and click Save & Apply. However, because of size limitation, UI will not be bale to display transactiond etail on web browser.

```json
{
  "MultiSignature": {
    "_enum": {
      "Ed25519": "[u8;64]",
      "Sr25519": "[u8;64]",
      "Ecdsa": "[u8;65]",
      "Eth": "[u8;65]",
      "SlhDsaSha2128s": "SlhDsaSha2128sMultiSig",
      "SlhDsaSha2128f": "SlhDsaSha2128fMultiSig",
      "SlhDsaSha2192s": "SlhDsaSha2192sMultiSig",
      "SlhDsaSha2192f": "SlhDsaSha2192fMultiSig",
      "SlhDsaSha2256s": "SlhDsaSha2256sMultiSig",
      "SlhDsaSha2256f": "SlhDsaSha2256fMultiSig",
      "SlhDsaShake128s": "SlhDsaShake128sMultiSig",
      "SlhDsaShake128f": "SlhDsaShake128fMultiSig",
      "SlhDsaShake192s": "SlhDsaShake192sMultiSig",
      "SlhDsaShake192f": "SlhDsaShake192fMultiSig",
      "SlhDsaShake256s": "SlhDsaShake256sMultiSig",
      "SlhDsaShake256f": "SlhDsaShake256fMultiSig"
    }
  },
  "SlhDsaSha2128sMultiSig":  { "signature": "[u8;7856]",  "public": "[u8;32]" },
  "SlhDsaSha2128fMultiSig":  { "signature": "[u8;17088]", "public": "[u8;32]" },
  "SlhDsaSha2192sMultiSig":  { "signature": "[u8;16224]", "public": "[u8;48]" },
  "SlhDsaSha2192fMultiSig":  { "signature": "[u8;35664]", "public": "[u8;48]" },
  "SlhDsaSha2256sMultiSig":  { "signature": "[u8;29792]", "public": "[u8;64]" },
  "SlhDsaSha2256fMultiSig":  { "signature": "[u8;49856]", "public": "[u8;64]" },
  "SlhDsaShake128sMultiSig": { "signature": "[u8;7856]",  "public": "[u8;32]" },
  "SlhDsaShake128fMultiSig": { "signature": "[u8;17088]", "public": "[u8;32]" },
  "SlhDsaShake192sMultiSig": { "signature": "[u8;16224]", "public": "[u8;48]" },
  "SlhDsaShake192fMultiSig": { "signature": "[u8;35664]", "public": "[u8;48]" },
  "SlhDsaShake256sMultiSig": { "signature": "[u8;29792]", "public": "[u8;64]" },
  "SlhDsaShake256fMultiSig": { "signature": "[u8;49856]", "public": "[u8;64]" }
}
```


**Step 3: Run the experiments using the custom Subxt client**
Clone the Subxt-myclient-alhdsa repo and run the commands. There are two branches: the master branch is a normal branch that generates blocks as per standard Substrate configuration, like 6-second block finalisation. The other branch is slhdsa-instant, which generates blocks instantly. This instant block generation avoids network latency and other delays and is hence preferred for benchmarking. So, it is advised to run the node using the slhdsa-instant branch for benchmarking but normal mode (finalise block every 6 seconds) for real-life node behaviour measurements. 

This client can create accounts using a seed, submit balance transfer transactions, measure various performance parameters like time to inclusion in a block, time to finalisation, signing time, extrinsic size and weight. This client also writes results to CSV for later analysis.

- **Clone the repo:**
git clone https://github.com/singhraman84/subxt-myclient-blockstat 

- **Switch to SLH-DSA branch:**

git branch subxt-myclient-blockstat-slhdsa


Three files: solochain_metadata.scale, chain.rs and chain_readable.rs are running node-specific and should be replaced by newly created files for your specific running node.

- **Generate the running node-related metadata required to run the client**
Generate metadata (You should have subxt-cli installed):

_subxt metadata --url ws://127.0.0.1:9944 > solochain_metadata.scale_

- **Create the chain.rs and chain_readable.rs inside the /src folder. **

_subxt codegen --url ws://127.0.0.1:9944 > src/chain.rs_

_cp src/chain.rs src/chain_readable.rs_

_rustfmt src/chain_readable.rs_

- **Build:**
cargo build --release

- **Run the client:**
First, generate the load. The load_generator.rs can generate transactions. The number of transactions can be provided by changing the value of the num_transactions variable. This code can use all available signers as given below:

_cargo run --release --bin load_generator sr_

_cargo run --release --bin load_generator ecdsa_

_cargo run --release --bin load_generator slh-sha2-128s_

The following variants of SLH-DSA are integrated: slh-sha2-128s, slh-sha2-128f, slh-sha2-192s, slh-sha2-192f, slh-sha2-256s, slh-sha2-256f, slh-shake-128s, slh-shake-128f, slh-shake-192s, slh-shake-192f, slh-shake-256s and slh-shake-256f. Replace the variant name in the above command as CLI arguement to selcet the SLH-DSA variant. 


Once one of the above instructions runs, the code will display the nearby block numbers where these transactions are stored in the blockchain. Go to the web browser and identify the correct block numbers by looking at the number of extrinscis saved in various blocks. Once the correct block numbers are identified, block_stat.rs can display the number of transactions and the block size in bytes, along with related statistics.  

_cargo run --release --bin block_stat -- <start_block_number> <end_block_number>_

For example:

_cargo run --release --bin block_stat -- 440 486_

For running statistics of blocks being generated on the chain, in a separate terminal, keep running:

_cargo run --release --bin block_running_stat_

This will use the modified subxt library (from my GitHub repo) and submit extrisnsics signed using ser25519, ecdsa, SLH-DSA and submit them to the running solochain. 

**Step 4: Explore the blocks and transactions in a web browser**
Again, visit the web browser that you configured in step 2. You should see the number of blocks generated, and on the right side, you will see a list of all transactions. Now, explore the transactions specifically transfer-related and note the account IDs which are associated with user accounts that used various DSAs, including SLH-DSA. 
