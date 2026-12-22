# Invariants

These are the properties the escrow program must preserve across every
instruction. Each course step adds the constraint that enforces one of them and
a test that proves violating it fails.

| ID | Invariant | Enforced by | Tests |
|---|---|---|---|
| **I1** | **Custody.** The vault is the associated token account of the escrow PDA for `token_mint_a`; only the program (via the escrow PDA signer seeds) can move tokens out of it. | `associated_token::mint = token_mint_a`, `associated_token::authority = escrow` on `MakeOffer`; stored `bump` + `seeds` | T-01 |
| **I2** | **Terms immutability.** Once created, `maker`, `token_mint_a`, `token_mint_b`, `initial_a`, `total_b_wanted`, `expires_at`, and `bump` never change. The escrow PDA is derived from `[b"escrow", maker]`, so one maker has one escrow at a time. | Fields written only in `make_offer`; `seeds = [b"escrow", maker.key().as_ref()]` | T-01, T-13 |
| **I3** | **Positive, bounded amounts.** `initial_a > 0`, `total_b_wanted > 0`, and every fill has `amount > 0`. `0 < remaining_a <= initial_a` and `0 <= remaining_b <= total_b_wanted`. A fill can never exceed `remaining_a`. | `require!(> 0)` in `make_offer` and `take_offer`; `require!(amount <= remaining_a)` | T-02, T-03, T-07, T-08 |
| **I4** | **Exact pricing and no rounding leak.** A fill of `amount_a` costs the proportional Token B amount computed from `initial_a` / `total_b_wanted`. Tracking `remaining_b` ensures cumulative payments reach `total_b_wanted` exactly; when the final fill empties `remaining_a`, the taker pays the exact `remaining_b`, and both `remaining_a` and `remaining_b` end at 0 together. | `remaining_b` updated per fill; final fill charged `remaining_b` | T-10 |
| **I5** | **Expiry is enforced in both directions.** `make_offer` rejects an `expires_at <= clock.unix_timestamp`. `take_offer` rejects when `clock.unix_timestamp >= expires_at`. The maker can always `cancel_offer` after expiry. | `require!(expires_at > now)`; `require!(now < expires_at)` | T-04, T-09 |
| **I6** | **No substitute accounts.** Every account the instruction trusts is cross-checked against `Escrow` state or PDA derivation: the taker's payment mint equals `escrow.token_mint_b` (`has_one`); the maker's payout ATA is derived from `escrow.maker` and `escrow.token_mint_b`; the vault is derived from the escrow PDA and `escrow.token_mint_a`; token programs are fixed `Program<'info, ...>` types; `cancel_offer` requires the maker's signature. `take_offer` works even when the maker has no ATA for Token B yet (it is created idempotently). | `has_one = token_mint_b`, `has_one = maker`, ATA constraints, `Program<...>` | T-06, T-11, T-13 |
| **I7** | **Clean lifecycle and dust handling.** When `remaining_a` reaches 0 (final fill) or on `cancel_offer`, the program drains the **entire** vault balance before closing the vault, so unsolicited dust sent directly to the vault cannot block closure. The final fill's negotiated amount goes to the taker and any excess dust goes to the maker; on cancel, everything goes to the maker. The vault account is closed and its rent returned; no vault remains open with `remaining_a == 0`. | Drain `vault.amount` (not just `remaining_a`) before `close_account` | T-12, T-14, T-15 |

## Why invariants matter for tests

An audit finding is a concrete transaction that breaks one of these invariants.
The test suite is organized as one test per step: each failing test first proves
the attack is possible, and the fix is accepted only when the same test passes.
