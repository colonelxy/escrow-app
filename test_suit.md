https://www.litesvm.com/docs/getting-started


# 1. Change your program code in programs/escrow/src/lib.rs
# 2. Rebuild for v0
anchor build --arch v0 --no-idl
# 3. Regenerate and copy the IDL
anchor idl build -p escrow -o target/idl/escrow.json
cp target/idl/escrow.json idls/escrow.json
# 4. Run tests
cargo test


Rule: **change `src/lib.rs` → rerun Step 2 → rerun tests.** Otherwise LiteSVM runs the
old bytecode and your test may pass/fail against stale code.


# 5. Run tests with the new IDL
cargo test --features idl