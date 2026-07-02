# arc02 · Slice 03: message classification

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| M-1 | `MessageKind {Authored, Context, Event}` (`#[non_exhaustive]`) + `kind` field/accessor on `NormalizedMessage`; slice01/02 tests updated; build clean | `cargo build`; grep the enum + field | serious | arc-plan v1.5 | open | | model marker |
| M-2 | Code `user`/`assistant` → `Authored` | `cargo test *_kind_authored` | serious | slice-doc | open | | |
| M-3 | Code `attachment` → `Context` (kept; `Meta` block(s) preserved) | `cargo test *_kind_context` | serious | slice-doc | open | | injected context, not a turn |
| M-4 | Code `system` → `Event` | `cargo test *_kind_event` | serious | slice-doc | open | | telemetry/structural |
| M-5 | Compaction bridge **re-homed**: a post-compaction authored message threads across the boundary to the pre-compaction tail (real shape confirmed in-trust-domain) | `cargo test *_compaction_rehome` | serious | arc-plan v1.5 | open | | the fiddly bit |
| M-6 | All 13 types still dispositioned; 4 envelope split {user/assistant→Authored, attachment→Context, system→Event}; 9 sidecars unchanged; none dropped | `cargo test code_disposition_*` (extended) | serious | slice-doc | open | | no regression |
| M-7 | `Debug` still redacts bodies; `kind` shown (non-secret) | `cargo test debug_redacts` (extended) | correctness | slice-doc | open | | API-18 holds |
| M-8 | Event-retention question answered in closing report; synthetic fixtures only; `clippy -D warnings` + `fmt` clean; no `unsafe` | inspect; run clippy/fmt; `grep unsafe`=none | serious | slice-doc | open | | quality floor |

## What Worked

_(At slice close.)_

## Closure

Closed at commit <pending> on <date>. Verified by: CDC + operator/CI cargo run.
Rows: 8. Done: <n>. Deferred: <n>. No-op: <n>.
Evidence strength: `attested` (CC) → `reproduced` (CDC structure/logic + operator cargo gates).
