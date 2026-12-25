# Escrow App — The Course
# Escrow App — The Course

**You will not read this course. You will attack it, then read the fix.**

Every step follows five moves:

1. **Invariant** — a statement that must always be true
2. **Your turn** — a question or challenge to solve before reading on
3. **The attack** — a transaction an adversary can send that breaks the invariant
4. **The fix** — the constraint that stops the attack
5. **The test** — a failing test proving the attack worked, then a passing test after the fix

Supporting material:

- [README.md](README.md) — overview, quickstart, test progression
- [docs/threat-model.md](docs/threat-model.md) — actors, assets, trust boundaries
- [docs/invariants.md](docs/invariants.md) — I1 through I7
- [docs/audit-checklist.md](docs/audit-checklist.md) — reusable Solana audit checklist
- [docs/dust-attack.md](docs/dust-attack.md) — deep dive on the biggest bug
- [tests/vulnerabilities.md](tests/vulnerabilities.md) — the self-audit challenge

---

## Step 0 — Get a working scaffold

This repository already contains the finished scaffold. For reference, here is
what was set up on top of `anchor init escrow-app`:

1. The default TypeScript test directory is not used — tests are Rust.
2. `programs/escrow-app/Cargo.toml` dependencies:

```toml
[dependencies]
anchor-lang = { version = "1.2.2", features = ["init-if-needed"] }
anchor-spl = "1.2.2"

[dev-dependencies]
litesvm = "0.15.0"
solana-message = "4"
solana-transaction = "4"
solana-signer = "3"
solana-keypair = "3"
solana-clock = { version = "3.1.1", features = ["wincode", "sysvar"] }
solana-system-interface = "3"
spl-token-interface = "2"
spl-associated-token-account-interface = "2"

[lib]
crate-type = ["cdylib", "lib"]
name = "escrow_app"
```

3. `Anchor.toml` test script:

```toml
[scripts]
test = "anchor build && cargo test --package escrow-app"
```

4. `package.json` only needs the Anchor CLI:

```json
{
  "name": "escrow-app",
  "version": "0.1.0",
  "private": true,
  "scripts": {
    "test": "anchor build && cargo test --package escrow-app"
  },
  "devDependencies": {
    "@anchor-lang/core": "^1.2.2"
  }
}
```

5. Verify the scaffold builds:

```bash
anchor build
```

You should see `target/deploy/escrow_app.so` produced. Stop here if the build
fails; fix the error before continuing.

---

## Step 1 — Your first handler (the naive version)

What you're building: the simplest possible `make_offer`. It creates an escrow
account, creates a vault token account, and moves the maker's Token A into the
vault. It has no security checks yet. That's the point — we'll attack it later.

Where the code goes: `programs/escrow-app/src/lib.rs`. The file has three
pieces: the state shape, the accounts context, and the handler.

### Piece 1 — The data shape: `Escrow`

An account on Solana is a byte array with an owner and a balance. When you mark
a Rust struct with `#[account]`, Anchor tells the runtime "this struct is the
shape of an account." Every field becomes a slice of bytes at a known offset.

```rust
#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub maker: Pubkey,
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub initial_a: u64,
    pub remaining_a: u64,
    pub total_b_wanted: u64,
    pub remaining_b: u64,
    pub expires_at: i64,
    pub bump: u8,
}
```

Line by line:

- `#[account]` — the attribute that says "this struct can live as a Solana
  account." Anchor generates serialization code that packs each field into bytes
  and unpacks them back.
- `#[derive(InitSpace)]` — generates a constant `Escrow::INIT_SPACE` equal to
  the total byte size of the struct. Anchor uses it to compute `space` when
  creating the account.
- `pub struct Escrow { ... }` — declares the struct.
- `pub maker: Pubkey` — the wallet address (32 bytes) of the person who made
  the offer. Stored so we can later say "only the maker can cancel."
- `pub token_mint_a: Pubkey` — the mint of the token the maker is offering.
- `pub token_mint_b: Pubkey` — the mint of the token the maker wants.
- `pub initial_a: u64` — how much Token A the maker originally offered. Never
  changes. It's the denominator for partial-fill math.
- `pub remaining_a: u64` — how much Token A is still available. Decreases with
  each fill.
- `pub total_b_wanted: u64` — the total Token B price for the full `initial_a`.
- `pub remaining_b: u64` — how much Token B is still owed. Ensures the maker is
  paid exactly, not short by rounding.
- `pub expires_at: i64` — a Unix timestamp. After this, the offer is invalid.
- `pub bump: u8` — the PDA bump seed, stored so we can re-derive the escrow
  address later when the program signs a transfer.

**Beginner note:** `Pubkey` is a 32-byte wallet address. `u64` is an unsigned
64-bit integer (a big positive number). `i64` is a signed 64-bit integer (can
be negative, which matters for pre-1970 timestamps even though we won't use
those).

### Piece 2 — The security surface: `MakeOffer`

This struct is not state. It describes which accounts the instruction requires
and what must be true about them. Anchor generates runtime checks from every
`#[account(...)]` attribute.

```rust
#[derive(Accounts)]
#[instruction(token_a_offered_amount: u64, token_b_wanted_amount: u64, expires_at: i64)]
pub struct MakeOffer<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", maker.key().as_ref()],
        bump,
    )]
    pub escrow: Account<'info, Escrow>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
    )]
    pub maker_ata_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = token_mint_a,
        associated_token::authority = escrow,
    )]
    pub vault: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
```

Line by line:

- `#[derive(Accounts)]` — marks this struct as "an instruction's account list."
  Anchor reads every field and every attribute and generates validation code.
- `#[instruction(...)]` — declares the instruction's data arguments in order so
  Anchor can parse the instruction bytes into those fields.
- `pub struct MakeOffer<'info>` — `'info` is a lifetime. Each account field
  borrows a runtime-managed slice of account data; the lifetime ties each
  borrow to the transaction's lifetime.
- `pub maker: Signer<'info>` — the maker account. `Signer` means "this account
  must have signed the transaction." `#[account(mut)]` means the balance
  changes (the maker pays rent).
- `pub escrow: Account<'info, Escrow>` with `init` — Anchor creates this
  account. `payer = maker` — the maker pays the rent.
  `space = 8 + Escrow::INIT_SPACE` — 8 bytes for the discriminator (a small
  hash that identifies this account type) plus the struct's size.
  `seeds = [b"escrow", maker.key().as_ref()]` and `bump` — this is a PDA
  (Program Derived Address). Only this program can sign for it, and the address
  is derived from those seeds.
- `pub token_mint_a: Account<'info, Mint>` — must be a valid SPL Mint account.
  Anchor verifies the account is owned by the SPL Token program and
  deserializes its data as a Mint.
- `pub token_mint_b: Account<'info, Mint>` — same.
- `pub maker_ata_a: Account<'info, TokenAccount>` with `mut`,
  `associated_token::mint = token_mint_a`,
  `associated_token::authority = maker` — this must be the maker's associated
  token account for Token A. Anchor derives the ATA address from
  `(maker, token_mint_a)` and checks that `maker_ata_a.key()` matches.
  `mut` because the program will debit it.
- `pub vault: Account<'info, TokenAccount>` with `init` — creates the vault as
  the ATA for `(escrow, token_mint_a)`. `authority = escrow` means only the
  escrow PDA can sign transfers from this vault. That is what makes the vault
  safe.
- `pub associated_token_program`, `pub token_program`,
  `pub system_program` — three program IDs. `Program<'info, X>` verifies each
  account is the specific program we expect. Using `AccountInfo` instead of
  `Program<X>` is a real vulnerability (an attacker could pass a fake token
  program).

**Beginner note:** the difference between "state" and "context": `Escrow` is
the data stored on-chain. `MakeOffer` is the list of accounts the instruction
needs to do its work, with checks that Anchor generates. The state gets
written inside the handler; the context gets validated before the handler even
starts.

### Piece 3 — The action: `make_offer` handler

The handler runs after all account checks pass. It writes to the escrow account
and moves tokens.

```rust
#[program]
pub mod escrow_app {
    use super::*;

    pub fn make_offer(
        ctx: Context<MakeOffer>,
        token_a_offered_amount: u64,
        token_b_wanted_amount: u64,
        expires_at: i64,
    ) -> Result<()> {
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
```

Line by line:

- `#[program]` — marks the module as "the instruction dispatcher." Every
  `pub fn` inside becomes a callable instruction.
- `pub mod escrow_app` — the module name (matches the crate name).
- `use super::*;` — brings the crate root's types into scope.
- `pub fn make_offer(...)` — the handler. Becomes `.methods.makeOffer(...)` in
  TypeScript, `.methods::MakeOffer` in Rust clients.
- `ctx: Context<MakeOffer>` — the runtime context. It bundles all accounts,
  already validated by the `MakeOffer` struct.
- `token_a_offered_amount: u64, token_b_wanted_amount: u64, expires_at: i64` —
  the instruction's data arguments, coming from the transaction bytes.
- `-> Result<()>` — returns either `Ok(())` on success or `Err(SomeError)`.
- `let escrow = &mut ctx.accounts.escrow;` — take a mutable reference so we can
  write fields. Without `&mut`, the compiler rejects any write.
- `escrow.maker = ctx.accounts.maker.key();` — store the maker's public key.
  `.key()` returns the 32-byte address.
- The rest of the writes copy the instruction arguments into the struct.
  `initial_a` and `remaining_a` start equal; they diverge as fills happen.
- `escrow.bump = ctx.bumps.escrow;` — Anchor computes the bump during the init
  and exposes it here. Store it so we can re-derive the PDA later.
- `let transfer_ctx = CpiContext::new(...)` — build a CPI context: "call this
  program with this instruction and these accounts." CPI means Cross-Program
  Invocation — our program calls the SPL Token program.
- `ctx.accounts.token_program.key()` — the program ID. Anchor 1.2 takes the
  program `Pubkey` directly in `CpiContext::new`.
- `Transfer { from, to, authority }` — the SPL Token Transfer instruction. It
  needs three accounts: source, destination, and authority (who is allowed to
  sign).
- `token::transfer(transfer_ctx, token_a_offered_amount)?` — send the CPI. The
  `?` means: if the transfer fails (maker doesn't have enough tokens), return
  the error immediately. The escrow account creation and all field writes are
  rolled back. That is the atomicity guarantee — either the whole instruction
  succeeds or nothing happens.

### Piece 4 — The proof: T-01 test

Slow, line-by-line walkthrough
This file is a test file for a Solana "escrow" program. Before going line-by-line, let me set the stage so nothing feels mysterious.

Big-picture context (read this first)
What is an escrow? It's a trustless swap. A "maker" locks 100 of Token A in a vault and says "I'll give these 100 A to anyone who gives me 50 of Token B." A "taker" later accepts. If no one accepts before a deadline, the maker can cancel and get their A back. This test file only tests the "maker creates the offer" part.

What is LiteSVM? A super-fast in-memory Solana simulator. Instead of running a real blockchain, tests spin up a fake one in RAM, load your compiled program (.so file), airdrop fake SOL, and send transactions. This makes tests run in milliseconds.

Key Solana words you'll see repeatedly:

Keypair — a public key (address) + private key. Like a wallet.

Pubkey — just an address (32 bytes).

Mint — the "type" of token (e.g., USDC).

ATA (Associated Token Account) — the standard place where a wallet stores a specific token. Derived deterministically from (wallet, mint).

PDA (Program Derived Address) — an address owned by a program, derived from seeds. Programs can "sign" for these.

Instruction — one action (like "transfer tokens").

Transaction — a bundle of instructions signed by one or more keypairs.

Anchor — a framework that simplifies writing Solana programs. #[program], accounts::..., instruction::... come from it.

Now line by line.

Imports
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
anchor_lang::prelude::Pubkey — the 32-byte address type.

instruction::Instruction — the struct describing one instruction (program ID + accounts + data).

program_pack::Pack — trait giving .unpack() for token accounts and mints (used later to read token balances).

system_program — the built-in Solana program that creates accounts and transfers SOL.

AccountDeserialize — trait with .try_deserialize(), used to decode our escrow account's data.

InstructionData — trait with .data(), used to serialize an Anchor instruction's arguments into bytes.

ToAccountMetas — trait with .to_account_metas(None), converts Anchor's typed accounts struct into the flat list of account metas a transaction needs.

LiteSVM — the in-memory Solana simulator.

Clock — the on-chain clock sysvar (gives us unix_timestamp).

Keypair — signer with public+private key.

Message, VersionedMessage — the "message" part of a transaction (list of instructions + blockhash + signers). "Versioned" allows newer transaction formats.

Signer — trait giving .pubkey() on a Keypair.

system_instruction — helpers like create_account for the System program (aliased to avoid clashing with the word "system").

VersionedTransaction — the actual transaction object you send.

get_associated_token_address — computes the ATA address from (wallet, mint).

create_associated_token_account — builds the instruction to create an ATA.

token_instruction — SPL Token helpers (mint, transfer, etc.), aliased.

TokenAccount, Mint — structs representing a token account and a mint.

TOKEN_PROGRAM_ID — the fixed program ID of the SPL Token program.

Constants
rust
const TOKEN_A_SUPPLY: u64 = 100;
const TOKEN_B_SUPPLY: u64 = 100;
How many units of Token A (minted to the maker) and Token B (minted to the taker) we create. These are test fixture values, not real supplies.

The Fixture struct
rust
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
A Fixture is a "prepared world" for a test. It bundles:

the simulated chain (svm),

the two users (maker, taker),

the two token types (mint_a, mint_b),

and the four ATAs (maker's A, maker's B, taker's A, taker's B).

Why keep all of this in one struct? So each test can call new_fixture() and immediately have a ready-to-use chain with users, mints, and funded token accounts — no need to repeat setup logic in every test.

load_program — loads your compiled escrow program into the simulator
rust
fn load_program(svm: &mut LiteSVM) {
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/escrow.so"
    ));
    svm.add_program(escrow::id(), bytes).unwrap();
}
include_bytes! reads a file at compile time and embeds its contents as &[u8].

env!("CARGO_TARGET_TMPDIR") is a Cargo-provided path to the test build's tmp directory. We walk up one directory (/..) and into deploy/ to find the compiled program named escrow.so. This is the built Solana program binary.

svm.add_program(escrow::id(), bytes) tells the simulator: "when someone calls program ID escrow::id(), run these bytes." escrow::id() comes from your program crate's declare_id!.

.unwrap() panics on failure; fine in a test.

Without this step, transactions to escrow::id() would fail because the simulator wouldn't know the program.

new_fixture — builds the whole test world
This is the big setup function. I'll break it into chunks.

Create simulator, load program, generate keys
rust
let mut svm = LiteSVM::new();
load_program(&mut svm);

let maker = Keypair::new();
let taker = Keypair::new();
let mint_a = Keypair::new();
let mint_b = Keypair::new();
LiteSVM::new() creates an empty fake chain.

load_program registers the escrow program.

Keypair::new() generates a fresh random keypair for each role. mint_a and mint_b are also keypairs — mints are created as regular accounts whose address we get to choose, so generating a keypair and using its pubkey is the standard way.

Give both users SOL
rust
svm.airdrop(&maker.pubkey(), 10_000_000_000).unwrap();
svm.airdrop(&taker.pubkey(), 10_000_000_000).unwrap();
airdrop gives the address lamports (1 SOL = 1_000_000_000 lamports), so they can pay transaction fees and rent. 10 SOL each. .pubkey() comes from the Signer trait.

Create and initialize the two mints
rust
let mint_rent = svm.minimum_balance_for_rent_exemption(Mint::LEN);
for mint in [&mint_a, &mint_b] {
    let ixs = [
        system_instruction::create_account(
            &maker.pubkey(),          // who pays rent
            &mint.pubkey(),           // new account address
            mint_rent,                // lamports to deposit
            Mint::LEN as u64,         // account data size
            &TOKEN_PROGRAM_ID,        // owner program
        ),
        token_instruction::initialize_mint2(
            &TOKEN_PROGRAM_ID,
            &mint.pubkey(),           // mint to initialize
            &maker.pubkey(),          // mint authority (who can mint)
            None,                     // freeze authority (none)
            6,                        // decimals
        )
        .unwrap(),
    ];
    send_ok(&mut svm, &ixs, &maker, &[&maker, mint]);
}
Key Solana idea: an account is just a byte buffer with an owner. To create a token mint you do two things:

system_instruction::create_account — makes a new account at address mint.pubkey(), pays rent (mint_rent), sets its data size to Mint::LEN, and hands ownership to the SPL Token program. The maker pays for it.

token_instruction::initialize_mint2 — tells the SPL Token program to treat those bytes as a mint, with the maker as the authority who can mint new tokens, 6 decimals.

Then send_ok(&mut svm, &ixs, &maker, &[&maker, mint]) submits both instructions in one transaction, signed by both the maker (payer) and the new mint keypair (proof the new account's key is ours). The loop repeats this for mint_a and mint_b.

mint_rent is the minimum lamports to keep the account "rent-exempt" forever — required in Solana since accounts that fall below the threshold get deleted.

Compute the four ATA addresses
rust
let maker_ata_a = get_associated_token_address(&maker.pubkey(), &mint_a.pubkey());
let maker_ata_b = get_associated_token_address(&maker.pubkey(), &mint_b.pubkey());
let taker_ata_a = get_associated_token_address(&taker.pubkey(), &mint_a.pubkey());
let taker_ata_b = get_associated_token_address(&taker.pubkey(), &mint_b.pubkey());
An ATA is the canonical token account for a (wallet, mint) pair — derived from those two addresses plus the Associated Token Program ID. So you don't generate it; you compute it. Here we compute the four combinations the test needs.

Create those ATAs on-chain
rust
let create_atas = [
    create_associated_token_account(&maker.pubkey(), &maker.pubkey(), &mint_a.pubkey(), &TOKEN_PROGRAM_ID),
    create_associated_token_account(&maker.pubkey(), &maker.pubkey(), &mint_b.pubkey(), &TOKEN_PROGRAM_ID),
    create_associated_token_account(&maker.pubkey(), &taker.pubkey(), &mint_a.pubkey(), &TOKEN_PROGRAM_ID),
    create_associated_token_account(&maker.pubkey(), &taker.pubkey(), &mint_b.pubkey(), &TOKEN_PROGRAM_ID),
];
send_ok(&mut svm, &create_atas, &maker, &[&maker]);
create_associated_token_account(payer, owner, mint, token_program) builds an instruction that creates the ATA. Note the first arg is who pays and the second is who owns the token account — that's why the maker pays for the taker's ATAs too. All four instructions fit in one transaction; only the maker signs (paying).

Mint tokens to the right owners
rust
let fund = [
    token_instruction::mint_to(
        &TOKEN_PROGRAM_ID,
        &mint_a.pubkey(),      // mint
        &maker_ata_a,          // destination token account
        &maker.pubkey(),       // authority (matches mint authority)
        &[],                   // extra signers (none)
        TOKEN_A_SUPPLY,        // amount = 100
    ).unwrap(),
    token_instruction::mint_to(
        &TOKEN_PROGRAM_ID,
        &mint_b.pubkey(),
        &taker_ata_b,
        &maker.pubkey(),
        &[],
        TOKEN_B_SUPPLY,
    ).unwrap(),
];
send_ok(&mut svm, &fund, &maker, &[&maker]);
Now the balances are:

Maker holds 100 of Token A.

Taker holds 100 of Token B.

This matches the escrow idea: maker wants to swap A for B, taker has the B. Notice maker gets A (their offered token) and taker gets B (their offered token) — the "side" of the trade each will contribute.

Return the world
rust
Fixture { svm, maker, taker, mint_a, mint_b, maker_ata_a, maker_ata_b, taker_ata_a, taker_ata_b }
Just packs everything into the struct and hands it to the caller. The test can now use f.maker, f.maker_ata_a, etc.

Three small helpers
The escrow PDA
rust
fn escrow_pda(maker: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"escrow", maker.as_ref()], &escrow::id()).0
}
find_program_address(seeds, program_id) returns (address, bump). We take the address (.0). The seeds are the byte string "escrow" plus the maker's address — meaning each maker gets a unique escrow account, so one maker can't accidentally reuse another's. This is a PDA: an address that is not a normal keypair, so no private key exists for it. Only the escrow program can "sign" for it via invoke_signed. That's why the program can safely hold the vault's tokens.

The vault ATA
rust
fn vault_for(escrow: &Pubkey, mint_a: &Pubkey) -> Pubkey {
    get_associated_token_address(escrow, mint_a)
}
The vault is just the ATA owned by the escrow PDA for mint_a. Convenient: the escrow PDA owns the vault, so the program controls funds.

Build a MakeOffer instruction
rust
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
    }.data();

    Instruction {
        program_id: escrow::id(),
        accounts: accounts.to_account_metas(None),
        data,
    }
}
Anchor autogenerates two helper types for every instruction in your program:

escrow::accounts::MakeOffer — a typed struct listing every account the instruction expects, in the exact order your #[derive(Accounts)] struct declared. You fill in real addresses here. associated_token_program and token_program are filled with constant program IDs; system_program is system_program::ID. .to_account_metas(None) turns this typed struct into the flat Vec<AccountMeta> a raw Instruction needs.

escrow::instruction::MakeOffer — a typed struct for the arguments. .data() (from InstructionData) serializes those arguments into the byte slice that becomes the instruction's data payload.

Then we assemble an Instruction from three parts:

program_id — which program handles this,

accounts — flat list of accounts,

data — serialized arguments.

That's exactly what the escrow program will receive on-chain, but packaged manually so our test can control it precisely.

Send a transaction and panic on failure
rust
fn send_ok(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    if let Err(err) = svm.send_transaction(tx) {
        panic!("transaction failed: {:?}\nlogs:\n{}", err.err, err.meta.pretty_logs());
    }
}
svm.latest_blockhash() — every Solana transaction needs a recent blockhash (a "freshness" token). We grab the current one.

Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash) — bundles instructions into a message, with the payer's pubkey marked as the fee payer. Message dedupes account metas and orders them so the fee payer comes first.

VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers) — signs the message with all provided signers and wraps it as a transaction. It verifies that every account marked as a signer actually signed; if not, it returns Err and .unwrap() panics.

svm.send_transaction(tx) — runs it. On success, Ok. On failure, you get an error with err.meta.pretty_logs() — the program's msg! output, which is the most useful debugging info. The panic! includes those logs so test failures are readable.

This helper is the "submit and require success" pattern used everywhere in the test.

Read the escrow account
rust
fn read_escrow(svm: &LiteSVM, escrow: &Pubkey) -> escrow::Escrow {
    let account = svm.get_account(escrow).expect("escrow account missing");
    let mut data: &[u8] = &account.data;
    escrow::Escrow::try_deserialize(&mut data).unwrap()
}
svm.get_account returns the raw account (lamports + bytes + owner) at that address.

escrow::Escrow::try_deserialize(&mut data) uses Anchor's AccountDeserialize to parse those bytes back into your typed struct. Anchor prepends an 8-byte discriminator to every account it owns, so .try_deserialize verifies that discriminator and then decodes the fields.

The &mut on data is required because Anchor's deserializer consumes bytes from the slice as it reads.

We now have a typed Escrow struct with .initial_a, .remaining_a, etc.

Read a token account balance
rust
fn token_balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
    let account = svm.get_account(token_account).expect("token account missing");
    TokenAccount::unpack(&account.data).expect("invalid token account").amount
}
TokenAccount::unpack(&account.data) uses the SPL Token Pack trait to parse the raw bytes into a TokenAccount struct.

.amount is the field we want — the balance.

Cheap and direct way to assert on-chain state.

"One hour from now"
rust
fn future(svm: &LiteSVM) -> i64 {
    let clock: Clock = svm.get_sysvar();
    clock.unix_timestamp + 3_600
}
svm.get_sysvar::<Clock>() reads the simulator's Clock sysvar. unix_timestamp is the simulated chain time in seconds. Adding 3,600 gives an expiry one hour in the future, guaranteed to be after "now" so the MakeOffer instruction's expiry check passes. Using the chain's clock (rather than SystemTime::now) is the correct way — the on-chain program only sees Clock, not your real machine's clock.

The test itself
rust
#[test]
fn t01_make_offer_store_terms() {
#[test] marks this as a Rust test. t01_... is a naming convention: test 1, and the name describes what it checks ("making an offer stores the terms").

Arrange
rust
let mut f = new_fixture();
let escrow = escrow_pda(&f.maker.pubkey());
let vault = vault_for(&escrow, &f.mint_a.pubkey());
let expires_at = future(&f.svm);
Build the world (f).

Compute the escrow PDA for the maker.

Compute the vault ATA (escrow owns it, holding Token A).

Pick an expiry an hour ahead.

At this point nothing has been sent to the chain yet — we've just computed addresses.

Build and send the instruction
rust
let ix = make_offer_ix(
    100,            // token_a_offered_amount
    50,             // token_b_wanted_amount
    expires_at,
    f.maker.pubkey(),
    f.maker_ata_a,
    escrow,
    vault,
    f.mint_a.pubkey(),
    f.mint_b.pubkey(),
);

send_ok(&mut f.svm, &[ix], &f.maker, &[&f.maker]);
We ask the program to create an offer: "I'll give 100 of A if someone gives me 50 of B, valid until expires_at." Only the maker signs. The program is expected to:

Create the escrow account (as the PDA) storing the terms,

Create/initialize the vault ATA owned by the escrow,

Transfer 100 A from maker_ata_a into vault.

send_ok would panic with logs if any of that failed.

Assert the on-chain results
rust
let e = read_escrow(&f.svm, &escrow);
assert_eq!(e.initial_a, 100);
assert_eq!(e.total_b_wanted, 50);
assert_eq!(e.remaining_a, 100);
assert_eq!(e.remaining_b, 50);
We deserialize the escrow account and check the stored fields:

initial_a = original amount offered (100),

total_b_wanted = total B requested (50),

remaining_a = how much A is still unclaimed (100 — nobody has taken any yet),

remaining_b = how much B is still needed (50).

initial_a and remaining_a differ only after a partial take. remaining_a/remaining_b are the "live" amounts, so a taker can make multiple smaller trades against the same escrow. Right now, they're equal to the initial values.

rust
assert_eq!(token_balance(&f.svm, &vault), 100);
assert_eq!(token_balance(&f.svm, &f.maker_ata_a), 0);
assert_eq!(token_balance(&f.svm, &f.maker_ata_b), 0);
Final state checks on token balances:

Vault now holds 100 A — the maker's deposit landed there.

Maker's A account is now 0 — they gave all 100 A to the vault.

Maker's B account is 0 — the maker never had any B (we minted B to the taker), so obviously still 0. This is a sanity check that the instruction didn't accidentally mint or transfer B to the maker.

The test ends without errors, so MakeOffer behaves as expected.

Putting it together
This file is a self-contained integration test for the MakeOffer instruction:

new_fixture builds a full simulated world with two users, two tokens, funded ATAs, and loads your compiled program.

Helper functions (escrow_pda, vault_for, make_offer_ix, send_ok, read_escrow, token_balance, future) hide the boilerplate so the test reads like plain English.

t01_make_offer_store_terms sends a MakeOffer with concrete numbers, then asserts the escrow account's fields and three token balances match what an honest escrow should produce.

The trickiest concepts, once more, because beginners usually trip on these:

ATAs vs. PDAs vs. keypairs. ATA = canonical token account (deterministic from wallet+mint). PDA = program-owned address that no one holds a private key for. Keypair = a real signable address. The vault is an ATA owned by a PDA, which is why only the program can move funds out of it.

Instructions vs. transactions. A transaction is a signed bundle of instructions. send_ok is a thin wrapper that builds one, signs it, and refuses to continue on failure.

Anchor autogenerated types. escrow::accounts::MakeOffer (which accounts) and escrow::instruction::MakeOffer (which arguments) are generated from your #[program] and #[derive(Accounts)] declarations — you never write them by hand.

Reading on-chain state in tests. Two different tools for two different byte layouts: try_deserialize for Anchor accounts (escrow) and unpack for SPL Token accounts (ATAs).

The test (bottom half):

```rust
#[test]
fn t01_make_offer_stores_terms() {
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
    assert_eq!(e.initial_a, 100);
    assert_eq!(e.total_b_wanted, 50);
    assert_eq!(e.remaining_a, 100);
    assert_eq!(e.remaining_b, 50);
    assert_eq!(token_balance(&f.svm, &vault), 100);
}
```

- `#[test]` — marks this as a Rust unit test.
- `let mut f = new_fixture();` — create the fixture. One call, everything ready.
- `let escrow = escrow_pda(&f.maker.pubkey());` — compute the escrow PDA the
  same way the program will.
- `let vault = vault_for(&escrow, &f.mint_a.pubkey());` — compute the vault ATA.
- `let expires_at = future(&f.svm);` — read the Clock sysvar and pick a
  timestamp one hour ahead.
- `let ix = make_offer_ix(...);` — build the instruction. The helper takes all
  needed pubkeys and returns an `Instruction`.
- `send_ok(&mut f.svm, &[ix], &f.maker, &[&f.maker]);` — send it. The two
  `f.maker` arguments are the payer and the signer.
- `let e = read_escrow(&f.svm, &escrow);` — read the created account back and
  deserialize it.
- `assert_eq!(e.initial_a, 100);` — prove 100 was stored.
- `assert_eq!(token_balance(&f.svm, &vault), 100);` — prove the vault holds
  100 tokens.

### Run it

```bash
anchor build
cargo test -p escrow-app t01_make_offer_stores_terms
```

You should see:

```text
running 1 test
test t01_make_offer_stores_terms ... ok

test result: ok. 1 passed; 0 failed
```

`anchor build` compiles your program into `target/deploy/escrow_app.so`.
`cargo test` loads that `.so` into LiteSVM and runs the test against it. The
first `cargo test` run compiles the test crate; subsequent runs take about a
second.

If T-01 fails, read the assertion message. Common issues:

- `target/deploy/escrow_app.so not found` — you ran `cargo test` without
  `anchor build` first.
- `AccountNotFound` — the escrow PDA calculation uses different seeds than the
  program. Check `seeds = [b"escrow", maker.key()]` matches `escrow_pda`.
- `ConstraintAssociated` — the vault ATA derivation differs. Check `vault_for`
  uses the escrow PDA as authority.

### Two questions before you come back

Answer them in your head. They are the check for whether the "why" behind the
code landed.

1. Why does `escrow.initial_a` never change while `escrow.remaining_a` does?
2. Why does the test compute the escrow PDA before sending the instruction?

If you can answer both without re-reading, you have Step 1. If not, re-read
Pieces 1 and 4.

### What you are on now

You have a working Anchor program with one instruction and one passing test.
The program is naive — it has no zero-amount check, no expiry check, and no
`has_one`. You now hold in your head three bugs that will be closed in the next
three steps.

Run the commands. Confirm T-01 passes. Then continue with Step 2.

---

## Roadmap — Steps 2 through 14

The remaining steps follow the same invariant → attack → fix → test format. See
[tests/vulnerabilities.md](tests/vulnerabilities.md) for the attack challenges
and [README.md](README.md#test-progression) for the test-to-step mapping.

| Step | Invariant touched | Attack | Fix | Tests | Status |
|---|---|---|---|---|---|
| 2 | I3 — positive amounts | Maker gives away tokens for free by offering or requesting 0 | `require!(token_a_offered_amount > 0)` and `require!(token_b_wanted_amount > 0)` in `make_offer` | T-02, T-03 | ⏳ |
| 3 | I5 — expiry at creation | Maker creates an offer with a past `expires_at`; it is immediately un-takeable | `require!(expires_at > Clock::get()?.unix_timestamp)` in `make_offer` | T-04 | ⏳ |
| 4 | I1, I4 — exchange | — (happy path) | Add `take_offer`: taker pays Token B to the maker's ATA B, vault releases Token A to the taker; partial fills supported | T-05 | ⏳ |
| 5 | I6 — substitute accounts | Taker passes a fake `token_mint_b` and pays in worthless tokens | `#[account(has_one = token_mint_b)]` on `escrow` and constrain taker's Token B account to `token_mint_b` | T-06 | ⏳ |
| 6 | I3 — bounds | Taker asks for more than `remaining_a`, or for 0 | `require!(amount > 0)` and `require!(amount <= remaining_a)` | T-07, T-08 | ⏳ |
| 7 | I5 — expiry at fill | Offer is taken after `expires_at` | `require!(Clock::get()?.unix_timestamp < expires_at)` in `take_offer` | T-09 | ⏳ |
| 8 | I4 — rounding leak | Partial fills rounded down leak 1 unit per fill to the taker | Compute payment proportionally, track `remaining_b`, and on the final fill charge the exact `remaining_b` | T-10 | ⏳ |
| 9 | I6 — missing maker ATA B | Taker cannot pay the maker if the maker has never created an ATA for Token B | Create the maker's ATA B idempotently inside `take_offer` | T-11 | ⏳ |
| 10 | I7 — cancellation | — (happy path) | Add `cancel_offer`: maker reclaims remaining Token A and the vault is closed | T-12 | ⏳ |
| 11 | I6 — authority | A non-maker calls `cancel_offer` to steal the vault | `seeds = [b"escrow", maker.key().as_ref()]` + `has_one = maker` and `maker: Signer` | T-13 | ⏳ |
| 12 | I7 — dust grief (take) | Attacker sends 1 unit of Token A directly to the vault, blocking close on final fill | Drain the vault's full balance (including dust) before closing on final fill | T-14 | ⏳ |
| 13 | I7 — dust grief (cancel) | Same dust donation blocks close on cancel | Drain the vault's full balance before closing on cancel | T-15 | ⏳ |
| 14 | Events | — | Emit `OfferTaken` when an offer is filled | T-16 | ⏳ |

For the deep dive on the most subtle bug, read
[docs/dust-attack.md](docs/dust-attack.md).
