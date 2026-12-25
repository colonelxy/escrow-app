# Escrow App — The Course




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



Keypair — a public key (address) + private key. Like a wallet.

Pubkey — just an address (32 bytes).

Mint — the "type" of token (e.g., USDC).

ATA (Associated Token Account) — the standard place where a wallet stores a specific token. Derived deterministically from (wallet, mint).

PDA (Program Derived Address) — an address owned by a program, derived from seeds. Programs can "sign" for these.

Instruction — one action (like "transfer tokens").

Transaction — a bundle of instructions signed by one or more keypairs.

Anchor — a framework that simplifies writing Solana programs. #[program], accounts::..., instruction::... come from it.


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
