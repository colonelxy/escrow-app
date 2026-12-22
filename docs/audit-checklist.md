# Solana program audit checklist

A reusable checklist for reviewing Anchor programs — especially token-moving
escrows and vaults. Each item maps to a concrete attack the reviewer should try
to write a failing test for.

## 1. Account validation and substitution

- [ ] Every account used in a token transfer or state write is derived from
      stored state or PDA seeds, not trusted from the instruction.
- [ ] Signer accounts actually require a signature (`Signer<'info>`, never a
      raw `AccountInfo` or `UncheckedAccount` used as authority).
- [ ] Stored authorities are cross-checked with `has_one` or explicit
      `require_keys_eq!`.
- [ ] Stored mints are cross-checked with `has_one` or `associated_token::mint`.
- [ ] Token accounts are constrained with `associated_token::mint` and
      `associated_token::authority` (or explicit token account checks).
- [ ] Vault authority is a PDA (escrow account), never a user wallet or an
      arbitrary account.
- [ ] PDA `seeds` and `bump` match between creation and later use; stored bump
      is used when re-deriving for CPIs.
- [ ] Program accounts are typed (`Program<'info, Token>`,
      `Program<'info, AssociatedToken>`, `Program<'info, System>`), not
      `AccountInfo`, so a fake program cannot be substituted.
- [ ] `init` PDAs cannot be re-initialized after close (seeds uniqueness, account
      closed state).
- [ ] Every account marked `mut` needs to be `mut`; every account that is
      written is marked `mut`.

## 2. Arithmetic and bounds

- [ ] All instruction amounts are checked for non-zero (`require!(amount > 0)`).
- [ ] Amounts are checked against available balance / remaining state
      (`amount <= remaining_a`).
- [ ] Overflow/underflow uses checked arithmetic (or `overflow-checks = true` in
      release profile — verify it is enabled).
- [ ] Partial-fill pricing cannot drift or leak rounding: track remaining owed
      and charge the exact remaining amount on the final fill.
- [ ] Sum of payouts cannot exceed deposits (conservation of tokens).
- [ ] Timestamps / durations are sanity checked (positive, future, bounded).

## 3. Timing

- [ ] Timestamps use the on-chain Clock sysvar (`Clock::get()`), not an
      account passed by the caller.
- [ ] Expiry checks reject the boundary correctly (`now < expires_at`).
- [ ] Creation rejects already-expired terms.
- [ ] Cancellation and recovery paths remain available after expiry.

## 4. Lifecycle, dust, and rent

- [ ] Every path that ends an offer closes the vault (and returns rent) or
      explicitly leaves it in a valid, usable state.
- [ ] The program handles balances changed outside the program: anyone can send
      tokens to a vault ATA (dust). Drain `vault.amount` — not the expected
      `remaining_a` — before closing.
- [ ] Closing token accounts requires zero balance; verify the drain happens
      before the close.
- [ ] No state can become permanently stuck (e.g., `remaining_a == 0` with an
      open vault, or vault unable to close).
- [ ] Rent payer and close destination are the intended authority.
- [ ] An offer cannot be partially filled and then cancelled in a way that
      breaks the other party's settlement expectations (define and test the
      intended policy).

## 5. CPI and token program

- [ ] Token transfers use `CpiContext` with the fixed token program and the
      correct authority (maker for deposits, escrow PDA with signer seeds for
      vault outflows).
- [ ] PDA signer seeds include the correct bump and match the escrow account.
- [ ] Token account ownership/mint checks are enforced by Anchor account types.
- [ ] Source and destination token accounts cannot be the same account.
- [ ] SPL Token program ID is constant; no Token-2022 confusion unless
      intended.

## 6. State and events

- [ ] Account discriminators / space calculations are correct
      (`8 + Struct::INIT_SPACE`).
- [ ] All fields written on creation are initialized (no default/zero leaks).
- [ ] Important state transitions emit events (`OfferTaken`, etc.).
- [ ] Error codes are distinct and messages are actionable.

## 7. Tests

- [ ] Every fix has a failing-then-passing test (`cargo test -p escrow-app`).
- [ ] Tests construct adversarial account lists, wrong mints, zero and oversized
      amounts, expired timestamps, and dust donations.
- [ ] Tests warp the Clock sysvar instead of sleeping.
- [ ] `cargo fmt --check` and `cargo clippy -- -D warnings` are clean.

## 8. The single takeaway

> Any account the program trusts but does not cross-check against state is a
> substitute-account attack. Any numeric field the attacker can set to zero, to
> a large value, or to a value larger than what is available is an arithmetic
> finding. Any timestamp the attacker can set to the past is a timing finding.
> Any balance an attacker can change outside your program (dust) is a lifecycle
> finding.
