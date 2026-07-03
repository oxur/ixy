# arc02 · Slice 05: identity + dedup + monotonic merge

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| MG-1 | `MessageKey = (Source, MessageId)` with `Eq`/`Hash`; derivable via `msg.key()`; cross-source keys distinct for equal uuids | `cargo test mg_key_*` | serious | slice-doc | open | | cross-source identity |
| MG-2 | Idempotent dedup: merging the same batch twice yields one entry per key | `cargo test mg_idempotent` | serious | slice-doc | open | | |
| MG-3 | Superset-merge: same key, differing `updated` → later `updated` wins (instant compare) | `cargo test mg_newer_wins` | serious | corpus-map §4 | open | | why v1.3 went structured |
| MG-4 | Monotonic: a key present in the corpus but absent from a later batch is retained | `cargo test mg_monotonic` | serious | design-doc §3.2 | open | | deletion inversion |
| MG-5 | Union across sources: Code + Desktop batches combine, keyed distinctly | `cargo test mg_union_sources` | serious | slice-doc | open | | |
| MG-6 | Same-key, same-`updated`, different content → deterministic pick (documented) | `cargo test mg_tiebreak` | correctness | slice-doc | open | | keep-existing (rare) |
| MG-7 | Merge is pure/in-memory (no persistence); `Corpus` API minimal | inspect: no I/O; API surface | correctness | slice-doc | open | | persistence = arc04 |
| MG-8 | Session-assembler question answered (merge is per-message → no assembly → pre-passes stay separate); synthetic fixtures; `clippy -D warnings` + `fmt`; no `unsafe` | closing report + clippy/fmt/`grep unsafe` | serious | slice-doc | open | | resolves the deferred call |

## What Worked

_(At slice close.)_

## Closure

Closed at commit <pending> on <date>. Verified by: CDC + operator/CI cargo run.
Rows: 8. Done: <n>. Deferred: <n>. No-op: <n>.
Evidence strength: `attested` (CC) → `reproduced` (CDC structure/logic + operator cargo gates).
