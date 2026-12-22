<div align="center">

# Escrow App — Taught as an Attacker

[![CI](https://github.com/colonelxy/escrow-app/actions/workflows/ci.yml/badge.svg)](https://github.com/colonelxy/escrow-app/actions/workflows/ci.yml)
[![Tests: 1](https://img.shields.io/badge/tests-1-brightgreen)](programs/escrow-app/tests/escrow_app.rs)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

**A Solana escrow program built from scratch. Every step has a test that proves an attack fails.**

</div>

---

## What you will build

A **trustless token swap**. The maker locks Token A in a vault. The taker pays Token B. The vault releases Token A. Either party can cancel. No attacker with any account list can drain the vault.

Three instructions:

- **`make_offer`** — the maker locks Token A in a vault and records the deal terms.
- **`take_offer`** — the taker pays Token B and receives Token A. Supports partial fills and expiry.
- **`cancel_offer`** — the maker reclaims Token A.

> **Current status: Step 1.** The program has the naive `make_offer` handler and one passing test (T-01). Steps 2–14 add the security checks, the remaining instructions, and their tests.

## The format

Every step follows five moves:

1. **Invariant** — a statement that must always be true
2. **Your turn** — a question or challenge to solve before reading on
3. **The attack** — a transaction an adversary can send that breaks the invariant
4. **The fix** — the constraint that stops the attack
5. **The test** — a failing test proving the attack worked, then a passing test after the fix

**You will not read this course. You will attack it, then read the fix.**

Read the full course in [COURSE.md](COURSE.md).

---

## Prerequisites

| Tool | Version | Install |
|---|---|---|
| Rust | 1.89+ | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Solana CLI | 4.x | `sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"` |
| Anchor | 1.2.2+ | `cargo install --locked anchor-cli@1.2.2` |
| Node | 20+ | `curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.0/install.sh \| bash && nvm install 20` |

Verify:

```bash
rustc --version    # 1.89+
solana --version   # 4.x
anchor --version   # 1.2.2+
node --version     # 20+
```

## Quickstart

```bash
git clone https://github.com/colonelxy/escrow-app.git
cd escrow-app
yarn install
anchor build                     # produces target/deploy/escrow_app.so
cargo test --package escrow-app  # runs the Rust tests via LiteSVM
```

At Step 1 there is one test, `t01_make_offer_stores_terms`, and it should pass.

## Repository layout

```text
escrow-app/
├── .github/workflows/
│   ├── ci.yml              ← build + tests on every push
│   ├── deploy-devnet.yml   ← deploy on tag
│   └── README.md           ← CI docs and secrets setup
├── programs/escrow-app/
│   ├── Cargo.toml          ← dependencies + LiteSVM dev-deps
│   ├── src/lib.rs          ← the program
│   └── tests/escrow_app.rs ← Rust tests, one per step
├── docs/
│   ├── threat-model.md     ← actors, assets, trust boundaries
│   ├── invariants.md       ← I1 through I7
│   ├── audit-checklist.md  ← reusable Solana audit checklist
│   └── dust-attack.md      ← deep dive on the biggest bug
├── tests/
│   └── vulnerabilities.md  ← self-audit challenge
├── Anchor.toml             ← test script override
├── package.json            ← Anchor CLI only
├── COURSE.md               ← the full course
└── README.md               ← you are here
```

## The five real bugs

Every bug below has a failing test (proving the attack works) and a passing test (proving the fix works).

| # | Bug | Attack | Fix | Test |
|---|---|---|---|---|
| 1 | Zero amounts | Maker gives away tokens for free | `require!(> 0)` | T-02, T-03 |
| 2 | Past expiry | Offer is immediately un-takeable | `clock.unix_timestamp < expires_at` | T-04 |
| 3 | Wrong mint substitute | Attacker drains vault | `has_one = token_mint_b` | T-06 |
| 4 | Rounding leak | Attacker underpays 1 unit per fill | track `remaining_b` | T-10 |
| 5 | Dust grief | Attacker locks vault forever | drain dust before close | T-14, T-15 |

## Test progression

Tests are numbered by the build step that adds them. Running the test suite tells you where you are in the course.

| Test | Asserts | Step |
|---|---|---|
| T-01 | make_offer happy path | 1 |
| T-02 | make_offer rejects zero A | 2 |
| T-03 | make_offer rejects zero B | 2 |
| T-04 | make_offer rejects past expiry | 3 |
| T-05 | take_offer happy path | 4 |
| T-06 | take_offer rejects wrong mint B | 5 |
| T-07 | take_offer rejects amount > remaining | 6 |
| T-08 | take_offer rejects zero amount | 6 |
| T-09 | take_offer rejects after expiry | 7 |
| T-10 | take_offer charges exact remaining_b | 8 |
| T-11 | take_offer works when maker has no ATA B | 9 |
| T-12 | cancel_offer happy path | 10 |
| T-13 | cancel_offer rejects non-maker | 11 |
| T-14 | dust drained on final take | 12 |
| T-15 | dust drained on cancel | 13 |
| T-16 | OfferTaken event emitted | 14 |

## How the tests work

Tests are written in Rust and run against [LiteSVM](https://github.com/LiteSVM/litesvm) — an in-process Solana runtime.

- **Speed:** the suite runs in about a second once compiled. No validator, no Docker, no Node toolchain at test time.
- **Clock control:** the expiry test (T-09) warps the Clock sysvar instead of sleeping.
- **Direct error access:** a failed transaction returns its logs, so tests can assert the specific error name.

Run one test:

```bash
cargo test -p escrow-app t01_make_offer_stores_terms
```

Run all tests:

```bash
cargo test -p escrow-app
```

**Why Rust tests:** an audit finding is proven by a failing test. Rust tests are what clients can drop directly into their own suite.

## How CI works

Every push to `main` runs `.github/workflows/ci.yml`:

1. Caches Rust, Solana CLI, Anchor, and Node modules between runs.
2. Installs the toolchain.
3. Runs `cargo fmt --check` and `cargo clippy -D warnings`.
4. Runs `anchor build` (produces the `.so` that LiteSVM loads).
5. Runs `cargo test --package escrow-app`.

Green badge = every step of the course has its test passing.

Every tag (`v0.1.0`, `v1.0.0`) triggers `deploy-devnet.yml`. See `.github/workflows/README.md` for the secret setup.

## Contributing

Found a bug we missed: open an issue with an attack sequence and a failing test.

Want to extend: fork, add a feature (oracle-pegged pricing, signed-taker gating), add a test, open a PR.

## The single takeaway

Any account the program trusts but does not cross-check against state is a substitute-account attack. Any numeric field the attacker can set to zero, to a large value, or to a value larger than what is available is an arithmetic finding. Any timestamp the attacker can set to the past is a timing finding. Any balance an attacker can change outside your program (dust) is a lifecycle finding.

## License

MIT — see [LICENSE](LICENSE).
