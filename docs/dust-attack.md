# The dust attack

The biggest bug in the escrow is not about stealing tokens. It is about
**preventing the vault from ever closing**, permanently locking the maker's rent
and any remaining tokens.

## Background: how the vault ends

The vault is an associated token account (ATA) owned by the escrow PDA:

- Address: `get_associated_token_address(escrow_pda, token_mint_a)`
- Authority: `escrow_pda`
- Balance: `remaining_a` at any point during the offer's life

When the offer is exhausted (`remaining_a == 0`) or cancelled, the program
should transfer the vault's tokens out and close the vault account, returning
the rent lamports to the maker.

The SPL Token program's `CloseAccount` instruction has one strict rule:

> The token account must have **zero balance** or the close fails with
> `TokenError::NonNativeHasBalance`.

## The attack

An attacker (or the maker, or anyone at all) sends **1 unit of Token A**
directly to the vault address with a plain SPL `transfer` instruction — outside
the escrow program.

The vault now holds:

```text
vault.amount = remaining_a + 1   (the dust)
```

The escrow account itself still says `remaining_a` — the program never saw the
extra token.

Now the taker performs the final fill:

1. The taker pays Token B for `remaining_a`.
2. The program transfers `remaining_a` of Token A to the taker.
3. `remaining_a` becomes 0.
4. The program tries to close the vault — and **fails**, because the vault still
   holds the 1 unit of dust.
5. If the program instead gates closing on `remaining_a == 0` only *after*
   attempting close, the transaction reverts: the offer stays stuck at
   `remaining_a == 0` forever. No one can take it, and if `cancel_offer` also
   tries to close the vault with a non-zero balance, the maker cannot cancel
   either.

The same grief works on `cancel_offer`: the maker calls cancel, the program
transfers `remaining_a` back, then tries to close — and fails on the dust. The
tokens are recovered but the vault account and its rent stay locked until
someone can remove the dust, which they cannot without the escrow PDA's
signature.

## Why it is a real bug

- **Cost to attacker:** 1 token unit (and transaction fees).
- **Impact:** the vault cannot close; rent is permanently locked; if the
  program's state transition fails atomically, the final fill itself can be
  blocked, so the taker cannot complete the trade and the maker cannot cancel.
- **Requires no signature from the maker or taker:** anyone can transfer tokens
  to a token account address.
- **Invisible to naive checks:** `remaining_a` is the program's source of truth
  for accounting, but `vault.amount` is the actual on-chain balance. They can
  diverge at any time.

## The fix

**Before closing the vault, drain the vault's entire actual balance
(`vault.amount`), not just `remaining_a`.**

On the final fill:

1. Transfer `remaining_a` to the taker (the negotiated amount).
2. If `vault.amount > 0` afterwards (dust), transfer the remainder to the maker
   (for example via the maker's ATA for Token A, created idempotently).
3. Now `vault.amount == 0`.
4. Close the vault; rent returns to the maker.

On cancel:

1. Transfer the entire vault balance (`vault.amount`, including any dust) to the
   maker.
2. Close the vault.

The key principle: **use the token account's actual balance for the drain; use
escrow state (`remaining_a`, `remaining_b`) only for pricing and accounting.**

## Tests

- **T-14 — dust drained on final take:** donate 1 unit of Token A to the vault
  before the final take; assert the take succeeds, the taker receives
  `remaining_a`, the vault is closed, and the dust is not lost/trapped.
- **T-15 — dust drained on cancel:** donate 1 unit of Token A to the vault, then
  cancel; assert the maker receives `remaining_a + 1`, and the vault is closed.

Both tests fail against a program that transfers only `remaining_a` and then
calls close. They pass once the full vault balance is drained before close.
