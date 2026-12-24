# CC assignment — arc02 arc-close: composition demo addendum (2 assertions)

You are **CC**. Tiny, dedicated task: the independent arc-close gate returned **PASS
WITH NOTES** — two class-(b) properties are proven at slice scale but not *reproduced*
in the arc demo. Add two assertions to the existing composition demo so it reproduces
(not inherits) every composition property. No new library code; synthetic fixtures only.

## File

`crates/ixy-core/tests/composition.rs` (extend the existing tests; reuse fixtures).

## The two assertions

1. **Desktop branch survival** (note 1). The `DESKTOP_CONV` fixture already has a fork
   (`dm-b1` and `dm-b2`, both parented on `dm-a`). Assert that **both fork leaves survive
   the merge** — i.e. after building the corpus, a message with id `dm-b1` **and** one
   with id `dm-b2` are both present (keep-all-branches, at arc scale). Put it in
   `b11_...` (the taxonomy/bridge/entities test) or a small dedicated test.

2. **Cross-source union** (note 2). Add a message from **each** source that shares the
   **same uuid string** (e.g. `"shared-uuid-1"` as a Code message and as a Desktop
   message), merge both into the corpus, and assert the corpus contains **both** — two
   distinct `MessageKey`s (one `Source::Code`, one `Source::Desktop`), each retrievable
   via `corpus.get(&MessageKey::new(source, id))`. This reproduces at arc scale the
   source-scoped-non-collision property that currently lives only in slice05's
   `mg_union_sources`. Put it in `b9_...` or a small dedicated test.

## Gates + report

Re-run the full gate: `cargo test --workspace` (the composition tests still green, now
with the two adds), `cargo clippy --all-targets -- -D warnings` (pedantic), `cargo fmt
--check`, `cargo doc --no-deps` — all exit 0 on a ≥1.88 toolchain. No `unsafe`. Report
the two new assertions + gates green. **You don't close the arc** — that's CDC's, after
the operator's full-workspace run (see `arc-close-runsheet.md`) and sign-off.
