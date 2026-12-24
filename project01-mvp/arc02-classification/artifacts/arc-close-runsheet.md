# arc02 arc-close — operator runsheet (full-workspace gate on ≥1.88)

**Purpose:** reproduce the arc02 cargo gates on the declared toolchain — this single
run turns B-4/B-5/B-6 and the composition demo from `attested` → `reproduced`, and is
the operator half of the arc close. **Who:** operator ([name withheld]), in the real repo.

## Prerequisites

- **Task #16 landed** — `Cargo.toml` has `rust-version = "1.88"` (edition 2024). ✔ (done)
- **Composition addendum** (the 2 assertions, if you chose to add them) landed by CC —
  see `arc-close-composition-addendum-prompt.md`. If you're accepting the gate notes
  instead, skip this and note it at sign-off.
- A stable toolchain **≥ 1.88** installed.

## The run (from the repo root)

```bash
cargo --version                                  # confirm ≥ 1.88
cargo build   --workspace                        # expect: exit 0
cargo test    --workspace                         # expect: exit 0, all tests pass
cargo clippy  --all-targets -- -D warnings        # expect: exit 0 (pedantic is on via [workspace.lints])
cargo fmt     --check                             # expect: exit 0 (silent)
cargo doc     --no-deps                           # expect: exit 0
```

All five must exit 0.

## Optional — exact-MSRV reproduction (closes gate note: "verified on 1.90, not 1.88")

```bash
rustup toolchain install 1.88.0
cargo +1.88.0 build --workspace && cargo +1.88.0 test --workspace   # expect: exit 0
```

If you'd rather, a 1.88-pinned CI job does this permanently — recommended, but not a
close-blocker.

## What "green" looks like

- `cargo test` prints a `test result: ok. N passed; 0 failed; …` line for the lib unit
  tests **and** for the `composition` integration test (the 5 B-row tests — `b7…b11`;
  with the addendum they carry the two extra assertions but stay 5 tests).
- No clippy warnings, no fmt diff, no doc errors.

## What to send back

Paste the `cargo test` summary line(s) (lib + composition) and confirm clippy/fmt/doc
were all 0 — or paste any non-zero output. That's the evidence CDC needs.

## On green

CDC finalizes the close: arc ledger **B-1…B-12 → done** (B-7…B-11 reproduced by this
run), project ledger **P-2 → done**, the arc `closing-report.md` gate line updated with
your sign-off — and **arc03 (analysis) activates**.
