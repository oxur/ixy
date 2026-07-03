# arc02 · Slice 05: identity + dedup + monotonic merge

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| MG-1 | `MessageKey = (Source, MessageId)` with `Eq`/`Hash`; derivable via `msg.key()`; cross-source keys distinct for equal uuids | `cargo test mg_key_*` | serious | slice-doc | done | attested: `mg_key_from_message_and_distinct_across_sources` — `MessageKey{source,id}` derives `Eq`/`Hash`; `NormalizedMessage::key()` = `(source, id)`; same uuid + different `Source` → `!=`. | cross-source identity |
| MG-2 | Idempotent dedup: merging the same batch twice yields one entry per key | `cargo test mg_idempotent` | serious | slice-doc | done | attested: `mg_idempotent` — merging the same batch twice → `len()==1` (equal `updated` is not *greater*, so keep-existing). | |
| MG-3 | Superset-merge: same key, differing `updated` → later `updated` wins (instant compare) | `cargo test mg_newer_wins` | serious | corpus-map §4 | done | attested: `mg_newer_wins` — newer `updated` replaces; older does NOT overwrite newer. `jiff::Timestamp` `Ord` (instant compare). | why v1.3 went structured |
| MG-4 | Monotonic: a key present in the corpus but absent from a later batch is retained | `cargo test mg_monotonic` | serious | design-doc §3.2 | done | attested: `mg_monotonic` — a later batch omitting `a` (adding `b`) retains `a` (`len()==2`). Merge only inserts/updates, never removes. | deletion inversion |
| MG-5 | Union across sources: Code + Desktop batches combine, keyed distinctly | `cargo test mg_union_sources` | serious | slice-doc | done | attested: `mg_union_sources` — the same uuid from Code + Desktop → two entries (`len()==2`), both retrievable by their source-scoped key. | |
| MG-6 | Same-key, same-`updated`, different content → deterministic pick (documented) | `cargo test mg_tiebreak` | correctness | slice-doc | done | attested: `mg_tiebreak` — a content-differing collider at the same key + `updated` keeps the **existing** entry (checked via the block's text field, not Debug). Rule documented on `Corpus::insert`. | keep-existing (rare) |
| MG-7 | Merge is pure/in-memory (no persistence); `Corpus` API minimal | inspect: no I/O; API surface | correctness | slice-doc | done | attested: `corpus.rs` imports only `std::collections` + `crate::` — no `std::fs`/`File`/I/O (the sole `grep` hit was "overwrite" in a comment). API: `Corpus::{new,insert,merge,get,len,is_empty,iter}` + `FromIterator`; `MessageKey::{new,source,id}`. | persistence = arc04 |
| MG-8 | Session-assembler question answered (merge is per-message → no assembly → pre-passes stay separate); synthetic fixtures; `clippy -D warnings` + `fmt`; no `unsafe` | closing report + clippy/fmt/`grep unsafe` | serious | slice-doc | done | attested: **verdict = NO unification** — merge is per-message by `MessageKey`, touches neither session assembly nor threading (each message carries its resolved `Thread`), so it is *not* a third consumer (closing report §Session-assembler). Synthetic fixtures; `clippy --all-targets -- -D warnings` (pedantic) 0; `fmt` 0; `doc` 0; 0 `unsafe`. | resolves the deferred call |

## What Worked

- **One rule, four properties.** "Later `updated` wins, keep-existing on a tie"
  yields idempotent + newer-wins + monotonic + union in a single `insert` — the
  merge logic is ~10 lines, and each ledger property is a corollary rather than a
  separate branch.
- **`Entry` API for one hashmap lookup** (not get-then-insert) — clippy-clean and
  the natural shape for compare-then-maybe-replace.
- **`jiff::Timestamp`'s `Ord` did the heavy lifting** — the whole reason
  slice02·v1.3 went structured; newer-wins is just `>` on instants.
- **Source-scoped key kills the cross-source collision by construction** — no
  runtime guard, the type makes equal-uuid-different-source unrepresentable as a
  single entry.
- **Tiebreak test reads the block text field, not `Debug`** — since `Block`'s
  `Debug` redacts bodies, a `{:?}` comparison would have been a vacuous test.

## Closure

Closed at commit <pending operator gate> on 2026-07-02. Verified by: CDC + operator/CI (pending).
Rows: 8. Done: 8. Deferred: 0. No-op: 0.
Evidence strength: all rows `attested` (CC) — awaiting CDC (structure/logic) +
operator/CI cargo gates (`build`/`test` 36 unit + 2 doctest/`clippy -D warnings`
pedantic/`fmt`/`doc`, all exit 0 locally) → `reproduced`.
Caveat: the pre-existing slice04 let-chain MSRV issue (task #16, handled
separately) still makes the workspace need Rust ≥1.88; slice05 adds **no** new
MSRV pressure (no let-chains). Local gates ran on 1.93.
