use anchor_lang::{
    solana_program::{program_pack::Pack, system_program},
    AccountDeserialize, InstructionData, ToAccountMetas,
};

use litesvm::LiteSVM;
use solana_clock::Clock;
use solana_sdk::{
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};

use solana_system_interface::instruction as system_instruction;
use spl_associated_token_account_interface::{
    address::get_associated_token_address, instruction::create_associated_token_account,
};

use spl_token_interface::{
    instruction as token_instruction,
    state::{Account as TokenAccount, Mint},
    ID as TOKEN_PROGRAM_ID,
};

const TOKEN_A_SUPPLY: u64 = 100;
const TOKEN_B_SUPPLY: u64 = 100;

#[test]
fn smoke_airdrop_funds_account() {
    // New in-memory chain
    let mut svm = LiteSVM::new();

    // a fresh walllet
    let user = Keypair::new();

    // Airdop 1 pseudo SOL to user wallet
    svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();

    let balance = svm.get_balance(&user.pubkey()).unwrap();
    assert_eq!(balance, 1_000_000_000);
    println!("Account funded with {} SOL", balance as f64 / 1e9);
}
