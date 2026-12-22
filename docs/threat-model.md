# Threat model

This document describes who can attack the escrow, what they want, and where the
program trusts data it does not control.

## Actors

| Actor | Capabilities | Honest? |
|---|---|---|
| **Maker** | Signs transactions; creates offers; deposits Token A; cancels offers; receives Token B | No — may try to cancel after a fill, reuse mint accounts, or trap a taker |
| **Taker** | Signs transactions; pays Token B; receives Token A; performs partial fills | No — may try to underpay, overfill, fill after expiry, or substitute a fake Token B mint |
| **Attacker** | Any signer with a wallet and a token account; can create arbitrary accounts, mints, and ATAs; can send tokens to any address; can craft arbitrary account lists | No |
| **Dust sender** | Anyone who can transfer Token A directly to the vault's ATA outside the program | No — may be the maker or an unrelated griefer |

There is no trusted admin, upgrade authority assumption, or off-chain oracle in
the core flow.

## Assets

1. **Token A in the vault** — the maker's offered tokens. The primary target.
2. **Token B paid by takers** — must reach the maker, not an attacker.
3. **Escrow account rent** — lamports locked in the `Escrow` PDA.
4. **Vault account rent** — lamports locked in the vault ATA.
5. **Offer availability** — the guarantee that an honest taker can fill an offer
   and an honest maker can recover funds.

## Trust boundaries and trusted programs

The program trusts only:

- **Runtime account ownership** — an account deserialized as `Account<'info, T>`
  is owned by the expected program (Anchor enforces this).
- **The SPL Token program** — fixed via `Program<'info, Token>`; never an
  arbitrary `AccountInfo`.
- **The Associated Token Account program** — fixed via
  `Program<'info, AssociatedToken>`.
- **The System program** — fixed via `Program<'info, System>`.
- **The Clock sysvar** — `Clock::get()` (runtime-provided timestamp).
- **Signatures** — `Signer<'info>` accounts actually signed the transaction.
- **PDAs** — addresses derived with `find_program_address` and the stored bump
  are controlled only by this program.

Everything else — mints, token accounts, balances, instructions arguments,
timestamps passed as arguments — is attacker-influenced until the program
validates it against stored state or hard-coded rules.

## Threat categories

### 1. Substitute accounts

The attacker passes an account that is valid in isolation (a real mint, a real
token account, a real token program) but is the wrong one. Dangerous when the
program trusts an account without cross-checking it against `Escrow` state or
PDA derivation.

Examples in this course:

- Passing a fake `token_mint_b` in `take_offer` so the maker is paid in worthless
  tokens while the vault is drained of Token A (closed by `has_one = token_mint_b`).
- Passing an arbitrary token account as the vault or the taker's source.

### 2. Arithmetic

Any numeric value the attacker sets — instruction amounts, remaining balances,
computed prices — may be zero, huge, or barely off.

Examples in this course:

- Zero `token_a_offered_amount` or `token_b_wanted_amount` gives tokens away for
  free (closed by `require!(> 0)`).
- Partial-fill rounding: a taker who rounds the payment down by one unit per
  fill underpays the maker (closed by tracking `remaining_b` and charging the
  exact remaining amount on the final fill).
- Taking more than `remaining_a`.

### 3. Timing

Any timestamp the attacker supplies may be in the past or in the future.

Examples in this course:

- Creating an offer with an already-expired `expires_at` makes it immediately
  un-takeable and locks the maker's rent/tokens until cancel (closed by
  rejecting past expiry in `make_offer`).
- Filling an offer after `expires_at` (closed by checking
  `clock.unix_timestamp < expires_at` in `take_offer`).

### 4. Lifecycle and unsolicited balance changes

The attacker can change state outside the program.

Examples in this course:

- Sending dust (1 unit of Token A) directly to the vault ATA. The vault balance
  is then larger than `remaining_a`. If the program tries to close the vault
  while it still holds tokens — or trusts `vault.amount == remaining_a` — the
  final fill or cancel fails and the vault is locked forever (closed by
  draining the vault's full balance before closing it).
- Re-initializing closed accounts, leaving rent locked, or failing to close the
  vault when the offer is exhausted.

### 5. Missing authority checks

- Anyone but the maker calling `cancel_offer` (closed by `has_one = maker` and
  `Signer` on the maker).
- A token transfer signed by a non-authority account.

## Out of scope

- Private-key compromise of the maker or taker.
- Bugs in the SPL Token or Associated Token Account programs themselves.
- Token-2022 extensions (transfer hooks, frozen accounts) — the course targets
  the classic SPL Token program.
- Off-chain front-end / RPC compromise.
