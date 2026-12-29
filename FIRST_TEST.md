# First LiteSVM test — setup guide for `escrow-app`

Guide followed: LiteSVM docs → [Getting Started](https://www.litesvm.com/docs/getting-started)
and [Testing Your Program](https://www.litesvm.com/docs/testing-your-program).

**Goal:** go from the current state (`programs/escrow/tests/test.rs` compiles, but
`cargo test -p escrow` runs **0 tests**) to two passing tests:

1. `smoke_airdrop_funds_account` — the site's first test (`create_account`), proving
   LiteSVM and the dependencies work in this project.
2. `t01_make_offer_store_terms` — the first real escrow test: calls `make_offer` on the
   real compiled program (`.so`) inside LiteSVM and checks the terms + vault deposit.

What T-01 proves (see `docs/invariants.md`):

- **I1 Custody** — 100 Token A left `maker_ata_a` and sits in `vault` (the ATA of the
  escrow PDA for mint A).
- **I2 Terms immutability** — the `Escrow` PDA stores maker, mints, `initial_a = 100`,
  `remaining_a = 100`, `total_b_wanted = 50`, `remaining_b = 50`, `expires_at`, `bump`.

Every step below was run against this repo (Anchor 1.2.2, Rust 1.89.0, `solana-sdk 3`,
`litesvm 0.11.0`) and both tests pass.

---

## 0. The site's flow mapped onto this repo

| LiteSVM site step | In this project |
|---|---|
| `cargo add --dev litesvm` + `cargo add --dev solana-sdk` | `solana-sdk = "3"` is already a dev-dep. `litesvm` is **missing** as a direct dev-dep → add `litesvm = "0.11"` (Step 1). |
| `mkdir tests` / create a test file | `programs/escrow/tests/test.rs` already exists — but it is not a test yet (Step 3). |
| `#[test] fn create_account()` → `LiteSVM::new()`, `airdrop`, `get_balance` | The smoke test (Step 5). |
| "Execute a transfer": build tx with `Transaction::new_signed_with_payer(..., svm.latest_blockhash())`, then `svm.send_transaction(tx)` | The `send_ok` helper (Step 6). |
| "Testing Your Program": build `.so`, `include_bytes!`, `svm.add_program(...)` | `load_program` (Step 6) + `anchor build --arch v0 --no-idl` (Step 2). |
| `cargo test -- --show-output` | `cargo test -p escrow -- --show-output` (workspace — you must pick the package). |

---

## 1. Inspection — what is already right, what blocks you

### Already right (do not redo)

- `programs/escrow/src/lib.rs` has the real program: `Escrow`, `MakeOffer`, `make_offer`.
  `declare_id!("FwDWiJdYETm68GDifzJeJ6mnQWBwBnm6mLXzVVXj4yiT")` matches
  `Anchor.toml`, `idls/escrow.json`, and `target/deploy/escrow-keypair.json`.
- `programs/escrow/Cargo.toml` `[lib]` has `crate-type = ["cdylib", "lib"]`.
  `cdylib` = the `.so` deployed on-chain; `lib` = what lets the test import the crate
  as `escrow::...`. Keep both.
- The program is already compiled: `target/deploy/escrow.so` exists and is newer than
  `lib.rs`, so LiteSVM has something to execute.
- Dev-dependencies already include everything the token setup needs:
  `solana-sdk = "3"`, `solana-clock` (features `wincode`, `sysvar`),
  `solana-system-interface = "3"`, `spl-token-interface = "2"`,
  `spl-associated-token-account-interface = "2"`.

### Must fix

1. **`litesvm` is not a direct dev-dependency.**
   `Cargo.lock` resolves `litesvm 0.11.0` (pulled in transitively by
   `anchor-litesvm 0.4.0` and `litesvm-utils 0.4.0`), but Cargo only lets a crate use
   its *direct* dependencies. `use litesvm::LiteSVM;` fails with "unresolved import"
   until you add it. → Step 1.

2. **`programs/escrow/tests/test.rs` is a copy of the program, not a test.**
   It repeats `declare_id!`, `Escrow`, `MakeOffer`, and `#[program] pub mod escrow`
   (with a stub `make_offer` that returns `Ok(())`) but has **no `#[test]` function**.
   `cargo test -p escrow` prints `running 0 tests`.
   Fix: delete that copy and `use escrow::...` from the real crate. Anchor's macros
   already generated what the test needs:
   - `escrow::id()` — from `declare_id!`
   - `escrow::Escrow` — the account struct (decode with `AccountDeserialize`)
   - `escrow::accounts::MakeOffer` — client-side accounts struct of `Pubkey`s
     (implements `ToAccountMetas`)
   - `escrow::instruction::MakeOffer` — args struct (implements `InstructionData::data()`)
   → Steps 3, 7, 8.

3. **Test run order.** LiteSVM does **not** compile Rust; it loads
   `target/deploy/escrow.so`. `cargo test` alone will never rebuild it, so after every
   change to `src/lib.rs` you must run `anchor build --arch v0 --no-idl` first.
   The repo's `test_suit.md` already documents this order. (`Anchor.toml`
   `[scripts] test = "cargo test"` does not build the `.so`; see Step 11.)

### Version warning (important in this repo)

Do **not** run plain `cargo add --dev litesvm`: it picks the newest 0.16.x line, which
depends on `solana-transaction 4.x` / `solana-message 4.x` / `solana-address ~2.6`.
This project's stack is `solana-sdk 3` + `anchor-lang 1.2.2` (solana-v3 feature), whose
`Transaction` / `Message` / `Pubkey(Address)` types are from the `solana-* 3` family.
Mixing them gives duplicate crate versions and type-mismatch compile errors.
Add `litesvm` **at 0.11** to match the already-locked graph.

### Ignore these (no effect on the first test)

- `programs/escrow/src/constants.rs`, `error.rs`, `instructions.rs`, `instructions/*`,
  `state.rs` — leftover from the old counter tutorial. `lib.rs` declares no `mod` for
  them, so they are not compiled. Do not import `state::Escrow` (it is a different,
  unused struct). Optional cleanup later.
- `anchor-lang = "1"` in `[dev-dependencies]` is redundant (same 1.2.2 as the normal
  dependency) — harmless, remove when convenient.
- `anchor-litesvm` / `litesvm-utils` are optional convenience wrappers; this guide uses
  raw LiteSVM like the site. Keeping them is fine.
- `escrow-test.t..rs` (repo root) and `test copy.md` are reference material — Cargo
  ignores the root file. Their imports (`solana_keypair`, `solana_message`,
  `solana_transaction`, `VersionedTransaction`) assume the older crate set that is no
  longer in `Cargo.toml`; use the `solana_sdk`-based imports from Step 4 instead.

---

## Step 1 — Add `litesvm` as a dev-dependency (pinned to 0.11)

Open `programs/escrow/Cargo.toml` and add one line under `[dev-dependencies]`:

```toml
litesvm = "0.11"
```

(Equivalent command: `cargo add --dev --package escrow litesvm@0.11`.)

Why `"0.11"`: it matches the version already in `Cargo.lock` (`0.11.0`), which is the
one `anchor-litesvm 0.4.0` / `litesvm-utils 0.4.0` were built for, and the one the
current `solana-sdk 3` types line up with.

Check (one version only):

```bash
cargo tree -p escrow -i litesvm
```

You should see `litesvm v0.11.0` listed under `escrow`. `Cargo.lock` gains an
`escrow → litesvm` edge only; no new crate versions.

---

## Step 2 — Build the `.so` LiteSVM will load

```bash
anchor build --arch v0 --no-idl
```

What happens:

- `anchor build` compiles `programs/escrow` to SBF bytecode and writes
  `target/deploy/escrow.so`.
- `--no-idl` skips IDL generation (tests use Rust types, not the IDL).
- `--arch v0` is the repo's documented rebuild step (`test_suit.md`); the current
  `escrow.so` was built that way and loads fine in `litesvm 0.11`. Note Anchor 1.2.2
  defaults to `--arch v3`, so always pass `--arch v0` (see Step 11 for `anchor test`).

Check the artifact exists and is fresh:

```bash
ls -l target/deploy/escrow.so
```

Rule: **change `src/lib.rs` → rerun Step 2 → rerun tests.** Otherwise LiteSVM runs the
old bytecode and your test may pass/fail against stale code.

---

## Step 3 — Reset `programs/escrow/tests/test.rs`

Delete the whole current file content (the copied `declare_id!`, `Escrow`, `MakeOffer`,
`#[program] pub mod escrow`). An integration-test file starts instead with imports of
the real programs crate, `litesvm`, and the Solana/Solana-SDK crates.

Cargo treats every file in `programs/escrow/tests/` as its own test crate; that crate
can `use escrow::...` because the program package's `[lib]` is `name = "escrow"` and
`crate-type` includes `"lib"`.

---

## Step 4 — Imports (what each one is for)

Paste at the top of `programs/escrow/tests/test.rs`:

```rust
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
    address::get_associated_token_address,
    instruction::create_associated_token_account,
};
use spl_token_interface::{
    instruction as token_instruction,
    state::{Account as TokenAccount, Mint},
    ID as TOKEN_PROGRAM_ID,
};
```

- `AccountDeserialize` — `.try_deserialize()` on `escrow::Escrow` (8-byte Anchor
  discriminator + Borsh fields).
- `InstructionData` — `.data()` on `escrow::instruction::MakeOffer` (serializes the
  instruction arguments + Anchor discriminator).
- `ToAccountMetas` — `.to_account_metas(None)` on `escrow::accounts::MakeOffer`
  (flattens the pubkey struct into the `Vec<AccountMeta>` a transaction needs).
- `Pack` — gives `Mint::LEN` and `TokenAccount::unpack(&data)`.
- `system_program::ID` — the System program account for `MakeOffer`.
- `LiteSVM` — the in-memory Solana runtime (site's `litesvm::LiteSVM`).
- `Clock` — read the current on-chain timestamp from the sysvar for `expires_at`.
- `Keypair`, `Signer` — `Keypair::new()` and `.pubkey()` (same imports the site uses:
  `solana_sdk::signature::{Keypair, Signer}`).
- `Instruction`, `Transaction`, `Pubkey` — build/send the transaction and derive PDAs
  (the site's `solana_sdk::transaction::Transaction` plus `svm.latest_blockhash()`).
- `system_instruction` — `create_account` for the mint accounts. (`solana-sdk 3` does
  not re-export `system_instruction`; `solana_system_interface` is already a dev-dep.)
- SPL interfaces — `get_associated_token_address`, `create_associated_token_account`,
  `token_instruction::initialize_mint2` / `mint_to`, `Mint`, `TokenAccount`,
  `TOKEN_PROGRAM_ID`. (`Account as TokenAccount` avoids a name clash with Anchor's
  `Account`.)

Also add the constant used by the test:

```rust
const TOKEN_A_SUPPLY: u64 = 100;
```

---

## Step 5 — Smoke test from the site (create + fund an account)

The site's first test: start an empty VM, airdrop 1 SOL, read the balance back.
Add the test, then run it **before** touching the program:

```rust
#[test]
fn smoke_airdrop_funds_account() {
    // Empty in-memory chain (built-ins like System/SPL are preloaded).
    let mut svm = LiteSVM::new();

    // A fresh wallet.
    let user = Keypair::new();

    // Fake SOL, no validator involved.
    svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();

    let balance = svm.get_balance(&user.pubkey()).unwrap();
    assert_eq!(balance, 1_000_000_000);
    println!("Account funded with {} SOL", balance as f64 / 1e9);
}
```

Run just this one and show stdout:

```bash
cargo test -p escrow smoke_airdrop_funds_account -- --show-output
```

Expected: `test smoke_airdrop_funds_account ... ok` and
`Account funded with 1 SOL`. If this fails, fix the environment (Step 1/2) before
continuing. First test-binary compile is slow (deps + link); later runs are seconds.

---

## Step 6 — Helpers: load the program, send txs, derive the PDA, read state

Add these five helpers after the imports/constant (before the tests).

### 6a. `load_program` — deploy the compiled program into LiteSVM

From the "Testing Your Program" page: build the `.so`, then `add_program`. LiteSVM does
not deploy from `Anchor.toml`; you pass the program ID and the bytes yourself.

```rust
fn load_program(svm: &mut LiteSVM) {
    // Path is relative to THIS file: programs/escrow/tests/test.rs →
    // ../../../ = repo root → target/deploy/escrow.so
    let bytes = include_bytes!("../../../target/deploy/escrow.so");
    svm.add_program(escrow::id(), bytes).unwrap();
}
```

- `escrow::id()` is the `declare_id!` address of the program crate; it must equal the ID
  the `.so` was built with (it does).
- `include_bytes!` embeds the file at **compile time**. Rebuilding the `.so` (Step 2)
  and rerunning `cargo test` recompiles the test because Cargo tracks the included file.

### 6b. `send_ok` — sign and send a transaction, print logs on failure

This is the site's "Execute a transfer" pattern:

```rust
fn send_ok(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let tx = Transaction::new_signed_with_payer(
        ixs,
        Some(&payer.pubkey()),
        signers,
        svm.latest_blockhash(),
    );
    if let Err(err) = svm.send_transaction(tx) {
        panic!(
            "transaction failed: {:?}\nlogs:\n{}",
            err.err,
            err.meta.pretty_logs()
        );
    }
}
```

- `svm.latest_blockhash()` — LiteSVM keeps a blockhash; use it like the site does.
- `signers` must include every required signer (payer + any new account keypairs).
- `svm.send_transaction(tx)` executes immediately; `litesvm 0.11` accepts a legacy
  `Transaction` directly (it converts to `VersionedTransaction` internally), so the
  site's simple `Transaction` style works — no `Message`/`VersionedTransaction` needed.
- On failure, `err.err` is the transaction/instruction error and `err.meta.pretty_logs()`
  prints the program logs (including Anchor error messages). Without this you only see
  “transaction failed”.

### 6c. `escrow_pda` — derive the escrow PDA

```rust
fn escrow_pda(maker: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"escrow", maker.as_ref()], &escrow::id()).0
}
```

Must match the seeds in `MakeOffer`: `seeds = [b"escrow", maker.key().as_ref()]`. One
escrow per maker.

### 6d. `read_escrow` — deserialize an `Escrow` account

```rust
fn read_escrow(svm: &LiteSVM, escrow: &Pubkey) -> escrow::Escrow {
    let account = svm.get_account(escrow).expect("escrow account missing");
    let mut data: &[u8] = &account.data;
    escrow::Escrow::try_deserialize(&mut data).unwrap()
}
```

`svm.get_account` returns the raw `Account` (lamports, data, owner). Anchor's
`try_deserialize` checks the 8-byte discriminator and Borsh-decodes the fields.

### 6e. `token_balance` — read an SPL token account's amount

```rust
fn token_balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
    let account = svm.get_account(token_account).expect("token account missing");
    TokenAccount::unpack(&account.data)
        .expect("invalid token account")
        .amount
}
```

`TokenAccount::unpack` comes from the `Pack` trait (165-byte SPL token account layout).

---

## Step 7 — Set up the accounts the test needs

Inside the test, after `LiteSVM::new()` + `load_program`, you need:

1. a funded `maker`;
2. two mints: `mint_a` (offered) and `mint_b` (wanted) — `MakeOffer` requires both;
3. `maker_ata_a` (the maker's associated token account for `mint_a`) holding 100 A.

```rust
let mut svm = LiteSVM::new();
load_program(&mut svm);

// 1. Fund the maker (10 SOL of fake lamports).
let maker = Keypair::new();
svm.airdrop(&maker.pubkey(), 10_000_000_000).unwrap();

// 2. Create + initialize two SPL mints. Each mint is a new account:
//    rent-exempt lamports, 82 bytes, owned by the Token program, and the
//    mint keypair signs its own creation.
let mint_a = Keypair::new();
let mint_b = Keypair::new();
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

// 3. Create the maker's ATA for mint A, then mint 100 A into it.
let maker_ata_a = get_associated_token_address(&maker.pubkey(), &mint_a.pubkey());
let create_ata_ix = create_associated_token_account(
    &maker.pubkey(),
    &maker.pubkey(),
    &mint_a.pubkey(),
    &TOKEN_PROGRAM_ID,
);
send_ok(&mut svm, &[create_ata_ix], &maker, &[&maker]);

let mint_ix = token_instruction::mint_to(
    &TOKEN_PROGRAM_ID,
    &mint_a.pubkey(),
    &maker_ata_a,
    &maker.pubkey(),
    &[],
    TOKEN_A_SUPPLY,
)
.unwrap();
send_ok(&mut svm, &[mint_ix], &maker, &[&maker]);
```

Notes:
- Two instructions can go in one transaction (`&ixs`) — LiteSVM runs them atomically.
- The mint account creation needs both `maker` (payer) and `mint` (new account key) as
  signers — that is why `send_ok` takes a `signers` slice.
- `mint_b` is only read by `MakeOffer` (`Account<Mint>` validation); no ATA for B is
  needed for T-01. Taker/ATAs for B are needed from T-05 (`take_offer`) onward — see the
  bigger fixture in `escrow-test.t..rs`.

---

## Step 8 — Build and send `make_offer`

```rust
// 4. Derive the escrow PDA and the vault (ATA of the escrow PDA for mint A).
let escrow = escrow_pda(&maker.pubkey());
let vault = get_associated_token_address(&escrow, &mint_a.pubkey());

// 5. Expiry = now + 1 hour, read from the Clock sysvar.
let clock: Clock = svm.get_sysvar();
let expires_at = clock.unix_timestamp + 3_600;

// 6. Accounts struct generated by Anchor: field names match the program's
//    MakeOffer accounts. Order/flags are derived from the constraints.
let accounts = escrow::accounts::MakeOffer {
    maker: maker.pubkey(),
    escrow,
    token_mint_a: mint_a.pubkey(),
    token_mint_b: mint_b.pubkey(),
    maker_ata_a,
    vault,
    associated_token_program: spl_associated_token_account_interface::program::id(),
    token_program: TOKEN_PROGRAM_ID,
    system_program: system_program::ID,
};

// 7. Instruction args struct generated by Anchor; .data() adds the
//    8-byte Anchor discriminator and serializes the three arguments.
let data = escrow::instruction::MakeOffer {
    token_a_offered_amount: 100,
    token_b_wanted_amount: 50,
    expires_at,
}
.data();

// 8. Assemble the instruction.
let make_offer_ix = Instruction {
    program_id: escrow::id(),
    accounts: accounts.to_account_metas(None),
    data,
};

// 9. Send it (maker pays and signs; the escrow PDA and vault ATA are created
//    by the program through `init`).
send_ok(&mut svm, &[make_offer_ix], &maker, &[&maker]);
```

Why these pieces:

- `escrow::accounts::MakeOffer` is **not** the `#[derive(Accounts)]` struct (that one
  holds `AccountInfo` wrappers). Anchor's `#[program]` macro generates a second,
  pubkey-only `accounts::MakeOffer` for clients, with the same field names, plus
  `to_account_metas` that sets signer/writable flags from the constraints
  (`maker` signer+mut, `escrow` mut, `vault` mut/init, …).
- `escrow::instruction::MakeOffer { .. }.data()` produces the exact instruction bytes
  `make_offer` expects (`token_a_offered_amount: u64`,
  `token_b_wanted_amount: u64`, `expires_at: i64` — order matters).
- `expires_at` must be in the future relative to the Clock sysvar; `svm.get_sysvar()`
  reads LiteSVM's Clock without any RPC.
- The vault is the ATA of the **escrow PDA** with `mint_a`; `MakeOffer` uses
  `associated_token::mint = token_mint_a, associated_token::authority = escrow`, so a
  wrong vault address fails the Anchor constraint.

---

## Step 9 — Assertions

```rust
// 10. The Escrow PDA was created and stores the terms.
let e = read_escrow(&svm, &escrow);
assert_eq!(e.maker, maker.pubkey());
assert_eq!(e.token_mint_a, mint_a.pubkey());
assert_eq!(e.token_mint_b, mint_b.pubkey());
assert_eq!(e.initial_a, 100);
assert_eq!(e.remaining_a, 100);
assert_eq!(e.total_b_wanted, 50);
assert_eq!(e.remaining_b, 50);
assert_eq!(e.expires_at, expires_at);

let (_, bump) = Pubkey::find_program_address(
    &[b"escrow", maker.pubkey().as_ref()],
    &escrow::id(),
);
assert_eq!(e.bump, bump);

// 11. 100 A moved from the maker's ATA into the vault.
assert_eq!(token_balance(&svm, &vault), 100);
assert_eq!(token_balance(&svm, &maker_ata_a), 0);
```

- `initial_a`/`remaining_a` start equal (full offer unfulfilled), same for
  `total_b_wanted`/`remaining_b`; they diverge once `take_offer` exists.
- `bump` equals the canonical bump for `[b"escrow", maker]`.
- The token assertions prove the CPI `token::transfer` in `make_offer` moved the
  tokens from maker to vault.

---

## Step 10 — Run the tests

```bash
# 1. Rebuild the bytecode LiteSVM loads (required after any program change)
anchor build --arch v0 --no-idl

# 2. Run the escrow package's tests (workspace: pick the package)
cargo test -p escrow -- --show-output
```

Expected tail:

```text
running 2 tests
smoke_airdrop_funds_account ... ok
t01_make_offer_store_terms ... ok
...
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Run a single test (what `README.md` shows, with the correct package name `escrow`):

```bash
cargo test -p escrow t01_make_offer_store_terms -- --show-output
```

---

## Step 11 — (optional) make `anchor test` / the script rebuild the `.so`

`Anchor.toml` currently has:

```toml
[scripts]
test = "cargo test"
```

That skips the build step, so it can run against a missing or stale `escrow.so`.
Two things to know before changing it:

- `anchor test` itself first runs `anchor build` **with the default arch (`v3`)** and
  would overwrite the `v0` `.so`. Override it with the env var
  `ANCHOR_BUILD_SBF_ARCH=v0`, or just keep using the manual steps from
  `test_suit.md`.
- `skip_local_validator = true` is already set at the top of `Anchor.toml` (valid
  Anchor 1.2.2 config), so `anchor test` would not start a validator.

Safest change if you want one command:

```toml
[scripts]
test = "anchor build --arch v0 --no-idl && cargo test -p escrow"
```

and run `ANCHOR_BUILD_SBF_ARCH=v0 anchor test --skip-build` (or simply keep running the
two commands from Step 10; nothing in the workflow requires `anchor test`).

---

## Complete `programs/escrow/tests/test.rs`

The full file you should end up with (paste in place of the old copy):

```rust
//! Integration tests for the escrow program, run on LiteSVM.
//!
//! Prerequisites (after every change to src/lib.rs):
//!   anchor build --arch v0 --no-idl      # writes target/deploy/escrow.so
//!   cargo test -p escrow -- --show-output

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
    address::get_associated_token_address,
    instruction::create_associated_token_account,
};
use spl_token_interface::{
    instruction as token_instruction,
    state::{Account as TokenAccount, Mint},
    ID as TOKEN_PROGRAM_ID,
};

const TOKEN_A_SUPPLY: u64 = 100;

// ─── Helpers ────────────────────────────────────────────────────────────────

fn load_program(svm: &mut LiteSVM) {
    let bytes = include_bytes!("../../../target/deploy/escrow.so");
    svm.add_program(escrow::id(), bytes).unwrap();
}

fn send_ok(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let tx = Transaction::new_signed_with_payer(
        ixs,
        Some(&payer.pubkey()),
        signers,
        svm.latest_blockhash(),
    );
    if let Err(err) = svm.send_transaction(tx) {
        panic!(
            "transaction failed: {:?}\nlogs:\n{}",
            err.err,
            err.meta.pretty_logs()
        );
    }
}

fn escrow_pda(maker: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"escrow", maker.as_ref()], &escrow::id()).0
}

fn read_escrow(svm: &LiteSVM, escrow: &Pubkey) -> escrow::Escrow {
    let account = svm.get_account(escrow).expect("escrow account missing");
    let mut data: &[u8] = &account.data;
    escrow::Escrow::try_deserialize(&mut data).unwrap()
}

fn token_balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
    let account = svm
        .get_account(token_account)
        .expect("token account missing");
    TokenAccount::unpack(&account.data)
        .expect("invalid token account")
        .amount
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[test]
fn smoke_airdrop_funds_account() {
    let mut svm = LiteSVM::new();

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();

    let balance = svm.get_balance(&user.pubkey()).unwrap();
    assert_eq!(balance, 1_000_000_000);
    println!("Account funded with {} SOL", balance as f64 / 1e9);
}

#[test]
fn t01_make_offer_store_terms() {
    let mut svm = LiteSVM::new();
    load_program(&mut svm);

    // Maker + two mints.
    let maker = Keypair::new();
    svm.airdrop(&maker.pubkey(), 10_000_000_000).unwrap();

    let mint_a = Keypair::new();
    let mint_b = Keypair::new();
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

    // Maker's ATA for mint A, funded with 100 A.
    let maker_ata_a = get_associated_token_address(&maker.pubkey(), &mint_a.pubkey());
    let create_ata_ix = create_associated_token_account(
        &maker.pubkey(),
        &maker.pubkey(),
        &mint_a.pubkey(),
        &TOKEN_PROGRAM_ID,
    );
    send_ok(&mut svm, &[create_ata_ix], &maker, &[&maker]);

    let mint_ix = token_instruction::mint_to(
        &TOKEN_PROGRAM_ID,
        &mint_a.pubkey(),
        &maker_ata_a,
        &maker.pubkey(),
        &[],
        TOKEN_A_SUPPLY,
    )
    .unwrap();
    send_ok(&mut svm, &[mint_ix], &maker, &[&maker]);

    // Escrow PDA + vault ATA.
    let escrow = escrow_pda(&maker.pubkey());
    let vault = get_associated_token_address(&escrow, &mint_a.pubkey());

    let clock: Clock = svm.get_sysvar();
    let expires_at = clock.unix_timestamp + 3_600;

    // Build make_offer from the program crate's generated types.
    let accounts = escrow::accounts::MakeOffer {
        maker: maker.pubkey(),
        escrow,
        token_mint_a: mint_a.pubkey(),
        token_mint_b: mint_b.pubkey(),
        maker_ata_a,
        vault,
        associated_token_program: spl_associated_token_account_interface::program::id(),
        token_program: TOKEN_PROGRAM_ID,
        system_program: system_program::ID,
    };
    let data = escrow::instruction::MakeOffer {
        token_a_offered_amount: 100,
        token_b_wanted_amount: 50,
        expires_at,
    }
    .data();
    let make_offer_ix = Instruction {
        program_id: escrow::id(),
        accounts: accounts.to_account_metas(None),
        data,
    };

    send_ok(&mut svm, &[make_offer_ix], &maker, &[&maker]);

    // Terms stored.
    let e = read_escrow(&svm, &escrow);
    assert_eq!(e.maker, maker.pubkey());
    assert_eq!(e.token_mint_a, mint_a.pubkey());
    assert_eq!(e.token_mint_b, mint_b.pubkey());
    assert_eq!(e.initial_a, 100);
    assert_eq!(e.remaining_a, 100);
    assert_eq!(e.total_b_wanted, 50);
    assert_eq!(e.remaining_b, 50);
    assert_eq!(e.expires_at, expires_at);

    let (_, bump) = Pubkey::find_program_address(
        &[b"escrow", maker.pubkey().as_ref()],
        &escrow::id(),
    );
    assert_eq!(e.bump, bump);

    // 100 A moved from maker ATA into the vault.
    assert_eq!(token_balance(&svm, &vault), 100);
    assert_eq!(token_balance(&svm, &maker_ata_a), 0);
}
```

---

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `unresolved import litesvm` | Step 1 missing: `litesvm` must be a direct dev-dependency in `programs/escrow/Cargo.toml`. |
| `cargo test -p escrow` prints `running 0 tests` | The old `test.rs` had no `#[test]` functions. Replace it per Step 3. |
| `failed to find target/deploy/escrow.so` / `include_bytes!` error | Step 2: run `anchor build --arch v0 --no-idl` from the repo root. |
| `add_program` unwrap panics / program won't load | Wrong program ID (must be `escrow::id()` = `FwDWi…`) or `.so` built with a different arch — rebuild with `--arch v0`. |
| Test passes/fails suspiciously after editing `lib.rs` | Stale `.so`: rerun Step 2. `include_bytes!` also needs a `cargo test` rerun after the rebuild. |
| After `cargo add --dev litesvm`: `expected Address, found Address` or `expected Transaction, found Transaction`-style errors | Two incompatible solana crate versions got pulled. Remove it and pin `litesvm = "0.11"` (matches `solana-sdk 3` and the lock). |
| Tx fails with `seeds constraint was violated` | Escrow PDA must be `find_program_address([b"escrow", maker], escrow::id())`; vault must be the ATA of that PDA for `mint_a`. |
| Tx fails with `AccountNotInitialized` / missing account | Maker ATA not created, or mint B not created (both required by `MakeOffer`). |
| A transaction fails and you only see “transaction failed” | Keep the `err.err` + `err.meta.pretty_logs()` panic from `send_ok` — it shows the Anchor error. |

---

## Where this leaves you

- `programs/escrow/tests/test.rs`: smoke test + T-01 (verified passing).
- Next tests (T-02 … T-16) are listed in `README.md` and `COURSE.md`. When you add
  `take_offer` tests you will need the bigger fixture from `escrow-test.t..rs`
  (`taker`, 4 ATAs, Token B supply). Copy the structure but keep the `solana_sdk`
  imports from Step 4 (the reference file's `solana_keypair` / `solana_message` /
  `solana_transaction` crates are not in this `Cargo.toml`).
- Stale references to ignore: `README.md` uses the old package name `escrow-app`
  (`-p escrow-app`) — this workspace's package is `escrow`; `escrow-test.t..rs` at
  the repo root is reference only, not part of the build.
