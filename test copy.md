

The program module
rust
#[program]
pub mod escrow {
    use super::*;
#[program] — Anchor scans this module and turns every pub fn that takes Context<T> into an on-chain instruction. It generates escrow::instruction::<Name> structs (used by the test's escrow::instruction::MakeOffer { ... }.data()), the program entrypoint, and account-metas derivation.

use super::*; — pulls Escrow, MakeOffer, the spl types, and Result into scope.

rust
    pub fn make_offer(
        ctx: Context<MakeOffer>,
        token_a_offered_amount: u64,
        token_b_wanted_amount: u64,
        expires_at: i64,
    ) -> Result<()> {
ctx: Context<MakeOffer> — the Anchor-generated context wrapping the validated accounts. Access them as ctx.accounts.maker, ctx.accounts.escrow, etc.

The three u64/i64 parameters must match the #[instruction(...)] declaration in MakeOffer.

-> Result<()> — Anchor's return type: Ok(()) on success, Err(anchor_lang::error::Error) on failure. The ? operator handles conversions.

Storing the terms
rust
        let escrow = &mut ctx.accounts.escrow;
        escrow.maker = ctx.accounts.maker.key();
        escrow.token_mint_a = ctx.accounts.token_mint_a.key();
        escrow.token_mint_b = ctx.accounts.token_mint_b.key();
        escrow.initial_a = token_a_offered_amount;
        escrow.remaining_a = token_a_offered_amount;
        escrow.total_b_wanted = token_b_wanted_amount;
        escrow.remaining_b = token_b_wanted_amount;
        escrow.expires_at = expires_at;
        escrow.bump = ctx.bumps.escrow;
let escrow = &mut ctx.accounts.escrow; — Anchor already deserialized the escrow from init, so we get a mutable reference to the in-memory struct. Modifications persist only if the instruction returns Ok (Anchor serializes back on success).

.key() on an account returns its Pubkey. On a typed Account<T>, it's the account address.

initial_a and remaining_a start equal — the full offer is unfulfilled. Same for total_b_wanted / remaining_b. Partial takes will later reduce remaining_* while initial_*/total_* stay fixed as historical records.

ctx.bumps.escrow — the PDA bump Anchor found during the init constraint, exposed through ctx.bumps. Saving it means later instructions (take_offer, cancel_offer) don't have to recompute it via find_program_address — they just read escrow.bump and use invoke_signed with [b"escrow", maker, &[bump]].

Transferring token A into the vault
rust
        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.key(),
            Transfer {
                from: ctx.accounts.maker_ata_a.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.maker.to_account_info(),
            },
        );
        token::transfer(transfer_ctx, token_a_offered_amount)?;
        Ok(())
    }
}
CpiContext::new(program_id, accounts_struct) — builds the context for a Cross-Program Invocation. The first arg is the target program's ID (here the SPL Token program, already validated by Program<'info, Token>). The second is the account struct that the target instruction expects.

Transfer { from, to, authority } — the accounts struct for SPL Token's Transfer instruction:

from — the maker's ATA for token A (debit).

to — the vault ATA (credit).

authority — must be the owner of from. Here, the maker. Since maker: Signer<'info> enforced that the maker signed the transaction, the SPL Token program's signature check passes.

.to_account_info() — converts Anchor's typed wrappers into the raw AccountInfo struct that CPIs need. Anchor's wrappers don't implement CpiContext directly.

token::transfer(transfer_ctx, token_a_offered_amount)? — invokes the transfer. The ? propagates any SPL Token error (e.g., insufficient funds) as an Anchor error.

Ok(()) — signals success. Anchor will now write escrow back to the account's data (its exit path). If this returned Err, the whole transaction reverts and the account changes roll back.

The complete test file
This is a full runnable integration test suite for the program above. It includes the original t01_make_offer_store_terms test plus three extra tests that verify the safety constraints on MakeOffer — the ones an attacker would try to bypass.

rust
use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{
            instruction::Instruction,
            program_pack::Pack,
            system_program,
        },
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_clock::Clock,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_system_interface::instruction as system_instruction,
    solana_transaction::versioned::VersionedTransaction,
    spl_associated_token_account_interface::{
        address::get_associated_token_address,
        instruction::create_associated_token_account,
    },
    spl_token_interface::{
        instruction as token_instruction,
        state::{Account as TokenAccount, Mint},
        ID as TOKEN_PROGRAM_ID,
    },
};

const TOKEN_A_SUPPLY: u64 = 100;
const TOKEN_B_SUPPLY: u64 = 100;

struct Fixture {
    svm: LiteSVM,
    maker: Keypair,
    taker: Keypair,
    mint_a: Keypair,
    mint_b: Keypair,
    maker_ata_a: Pubkey,
    maker_ata_b: Pubkey,
    taker_ata_a: Pubkey,
    taker_ata_b: Pubkey,
}

fn load_program(svm: &mut LiteSVM) {
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/escrow.so"
    ));
    svm.add_program(escrow::id(), bytes).unwrap();
}

fn new_fixture() -> Fixture {
    let mut svm = LiteSVM::new();
    load_program(&mut svm);

    let maker = Keypair::new();
    let taker = Keypair::new();
    let mint_a = Keypair::new();
    let mint_b = Keypair::new();

    svm.airdrop(&maker.pubkey(), 10_000_000_000).unwrap();
    svm.airdrop(&taker.pubkey(), 10_000_000_000).unwrap();

    let mint_rent = svm.minimum_balance_for_rent_exemption(Mint::LEN);
    for mint in [&mint_a, &mint_b] {
        let ixs = [
            system_instruction::create_account(
                &maker.pubkey(),
                &mint.pubkey(),
                mint_rent,
                Mint::LEN as u64,
                &TOKEN_PROGRAM_ID,
            ),
            token_instruction::initialize_mint2(
                &TOKEN_PROGRAM_ID,
                &mint.pubkey(),
                &maker.pubkey(),
                None,
                6,
            )
            .unwrap(),
        ];
        send_ok(&mut svm, &ixs, &maker, &[&maker, mint]);
    }

    let maker_ata_a = get_associated_token_address(&maker.pubkey(), &mint_a.pubkey());
    let maker_ata_b = get_associated_token_address(&maker.pubkey(), &mint_b.pubkey());
    let taker_ata_a = get_associated_token_address(&taker.pubkey(), &mint_a.pubkey());
    let taker_ata_b = get_associated_token_address(&taker.pubkey(), &mint_b.pubkey());

    let create_atas = [
        create_associated_token_account(&maker.pubkey(), &maker.pubkey(), &mint_a.pubkey(), &TOKEN_PROGRAM_ID),
        create_associated_token_account(&maker.pubkey(), &maker.pubkey(), &mint_b.pubkey(), &TOKEN_PROGRAM_ID),
        create_associated_token_account(&maker.pubkey(), &taker.pubkey(), &mint_a.pubkey(), &TOKEN_PROGRAM_ID),
        create_associated_token_account(&maker.pubkey(), &taker.pubkey(), &mint_b.pubkey(), &TOKEN_PROGRAM_ID),
    ];
    send_ok(&mut svm, &create_atas, &maker, &[&maker]);

    let fund = [
        token_instruction::mint_to(
            &TOKEN_PROGRAM_ID, &mint_a.pubkey(), &maker_ata_a,
            &maker.pubkey(), &[], TOKEN_A_SUPPLY,
        ).unwrap(),
        token_instruction::mint_to(
            &TOKEN_PROGRAM_ID, &mint_b.pubkey(), &taker_ata_b,
            &maker.pubkey(), &[], TOKEN_B_SUPPLY,
        ).unwrap(),
    ];
    send_ok(&mut svm, &fund, &maker, &[&maker]);

    Fixture {
        svm, maker, taker, mint_a, mint_b,
        maker_ata_a, maker_ata_b, taker_ata_a, taker_ata_b,
    }
}

fn escrow_pda(maker: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"escrow", maker.as_ref()], &escrow::id()).0
}

fn vault_for(escrow: &Pubkey, mint_a: &Pubkey) -> Pubkey {
    get_associated_token_address(escrow, mint_a)
}

fn make_offer_ix(
    token_a_offered_amount: u64,
    token_b_wanted_amount: u64,
    expires_at: i64,
    maker: Pubkey,
    maker_ata_a: Pubkey,
    escrow: Pubkey,
    vault: Pubkey,
    token_mint_a: Pubkey,
    token_mint_b: Pubkey,
) -> Instruction {
    let accounts = escrow::accounts::MakeOffer {
        maker,
        escrow,
        token_mint_a,
        token_mint_b,
        maker_ata_a,
        vault,
        associated_token_program: spl_associated_token_account_interface::program::id(),
        token_program: TOKEN_PROGRAM_ID,
        system_program: system_program::ID,
    };
    let data = escrow::instruction::MakeOffer {
        token_a_offered_amount,
        token_b_wanted_amount,
        expires_at,
    }
    .data();

    Instruction {
        program_id: escrow::id(),
        accounts: accounts.to_account_metas(None),
        data,
    }
}

fn send_ok(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    if let Err(err) = svm.send_transaction(tx) {
        panic!(
            "transaction failed: {:?}\nlogs:\n{}",
            err.err,
            err.meta.pretty_logs()
        );
    }
}

/// Like `send_ok` but asserts the transaction FAILS. Used for constraint tests.
fn send_fail(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    assert!(
        svm.send_transaction(tx).is_err(),
        "expected transaction to fail, but it succeeded"
    );
}

fn read_escrow(svm: &LiteSVM, escrow: &Pubkey) -> escrow::Escrow {
    let account = svm.get_account(escrow).expect("escrow account missing");
    let mut data: &[u8] = &account.data;
    escrow::Escrow::try_deserialize(&mut data).unwrap()
}

fn token_balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
    let account = svm.get_account(token_account).expect("token account missing");
    TokenAccount::unpack(&account.data).expect("invalid token account").amount
}

fn future(svm: &LiteSVM) -> i64 {
    let clock: Clock = svm.get_sysvar();
    clock.unix_timestamp + 3_600
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t01_make_offer_store_terms() {
    let mut f = new_fixture();
    let escrow = escrow_pda(&f.maker.pubkey());
    let vault = vault_for(&escrow, &f.mint_a.pubkey());
    let expires_at = future(&f.svm);
    let ix = make_offer_ix(
        100, 50, expires_at,
        f.maker.pubkey(), f.maker_ata_a, escrow, vault,
        f.mint_a.pubkey(), f.mint_b.pubkey(),
    );

    send_ok(&mut f.svm, &[ix], &f.maker, &[&f.maker]);

    let e = read_escrow(&f.svm, &escrow);
    assert_eq!(e.maker, f.maker.pubkey());
    assert_eq!(e.token_mint_a, f.mint_a.pubkey());
    assert_eq!(e.token_mint_b, f.mint_b.pubkey());
    assert_eq!(e.initial_a, 100);
    assert_eq!(e.total_b_wanted, 50);
    assert_eq!(e.remaining_a, 100);
    assert_eq!(e.remaining_b, 50);
    assert_eq!(e.expires_at, expires_at);
    assert_eq!(token_balance(&f.svm, &vault), 100);
    assert_eq!(token_balance(&f.svm, &f.maker_ata_a), 0);
    assert_eq!(token_balance(&f.svm, &f.maker_ata_b), 0);
}

#[test]
fn t02_make_offer_rejects_duplicate() {
    // The `init` constraint on `escrow` fails if the PDA already exists.
    let mut f = new_fixture();
    let escrow = escrow_pda(&f.maker.pubkey());
    let vault = vault_for(&escrow, &f.mint_a.pubkey());
    let expires_at = future(&f.svm);

    let ix1 = make_offer_ix(
        100, 50, expires_at,
        f.maker.pubkey(), f.maker_ata_a, escrow, vault,
        f.mint_a.pubkey(), f.mint_b.pubkey(),
    );
    send_ok(&mut f.svm, &[ix1], &f.maker, &[&f.maker]);

    let ix2 = make_offer_ix(
        100, 50, expires_at + 60,
        f.maker.pubkey(), f.maker_ata_a, escrow, vault,
        f.mint_a.pubkey(), f.mint_b.pubkey(),
    );
    send_fail(&mut f.svm, &[ix2], &f.maker, &[&f.maker]);
}

#[test]
fn t03_make_offer_rejects_wrong_ata() {
    // The `associated_token::mint = token_mint_a` constraint rejects a
    // token account whose actual mint doesn't match token_mint_a.
    let mut f = new_fixture();
    let escrow = escrow_pda(&f.maker.pubkey());
    let vault = vault_for(&escrow, &f.mint_a.pubkey());
    let expires_at = future(&f.svm);

    // Deliberately pass maker_ata_b (mint_b) as maker_ata_a.
    let ix = make_offer_ix(
        100, 50, expires_at,
        f.maker.pubkey(),
        f.maker_ata_b,   // ← wrong ATA
        escrow, vault,
        f.mint_a.pubkey(), f.mint_b.pubkey(),
    );
    send_fail(&mut f.svm, &[ix], &f.maker, &[&f.maker]);
}

#[test]
fn t04_make_offer_rejects_wrong_mint_arg() {
    // If we pass mint_b as token_mint_a, the `associated_token::mint`
    // constraint on maker_ata_a (which truly holds mint_a) fails.
    let mut f = new_fixture();
    let escrow = escrow_pda(&f.maker.pubkey());
    // Vault computed with the *wrong* mint so the constraint check runs.
    let vault = vault_for(&escrow, &f.mint_b.pubkey());
    let expires_at = future(&f.svm);

    let ix = make_offer_ix(
        100, 50, expires_at,
        f.maker.pubkey(), f.maker_ata_a, escrow, vault,
        f.mint_b.pubkey(), f.mint_a.pubkey(),   // ← swapped
    );
    send_fail(&mut f.svm, &[ix], &f.maker, &[&f.maker]);
}
What the new tests verify
Test	What it exercises	Why it matters
t01_make_offer_store_terms	Happy path: escrow fields are populated, 100 A moved into the vault, maker's ATA drained, maker's B untouched	Baseline functionality
t02_make_offer_rejects_duplicate	init on the escrow PDA fails if the account already exists	Prevents maker from overwriting an active offer
t03_make_offer_rejects_wrong_ata	associated_token::mint = token_mint_a rejects a token account whose mint doesn't match	Prevents account-substitution: an attacker can't feed a different token account
t04_make_offer_rejects_wrong_mint_arg	associated_token::mint = token_mint_a rejects the mint argument not matching the ATA	Same protection, tested from the other side
The key idea behind t03/t04: if Anchor's associated_token::* constraints weren't there, a malicious caller could pass their own token account as maker_ata_a and the program would happily debit it into the vault — a free-offer exploit. The two tests prove those checks are doing their job.

What to test once you add more instructions
The program currently only has make_offer. When you add take_offer and cancel_offer, follow the same pattern:

Happy path (t05_take_offer_transfers_a_and_b, t06_cancel_offer_refunds_maker).

Constraint tests: wrong maker, expired offer, insufficient B, PDA bump tampering, wrong vault account.

Boundary tests: partial takes that exhaust remaining_a exactly, take_offer at expires_at, cancel_offer before expires_at (should fail).

The fixture and helpers (send_ok, send_fail, token_balance, read_escrow, future) give you everything you need — you just add the new make_*_ix builders for the other instructions and reuse the setup.