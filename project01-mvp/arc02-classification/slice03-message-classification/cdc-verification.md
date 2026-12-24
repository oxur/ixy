# arc02 · slice03 — message classification — CDC verification

**Seat:** CDC (independent verifier). **Date:** 2026-07-01. **Verifies:** CC's
closing ledger (M-1…M-8, all `attested`) against the actual source (`taxonomy.rs`,
`message.rs`, `code.rs`). **Verdict:** **implementation reproduced by reading;
correct.** Cargo exit-code rows attested, pending operator run (same posture as
prior slices). No defects. The compaction finding is real and soundly handled;
dispositions below.

## Per-row verdict

| Row | CDC | Note |
|-----|-----|------|
| M-1 MessageKind + kind | **reproduced** | `MessageKind{Authored,Context,Event}` `#[non_exhaustive]` in taxonomy.rs; `kind` field + `kind()` + `with_kind()`; `new()` defaults `Authored`; `Debug` shows `kind`. |
| M-2 authored | **reproduced** | `kind_of`: user/assistant → `Authored`. |
| M-3 context | **reproduced** | `attachment` → `Context`, `Meta{kind:"attachment"}` block preserved (kept, not dropped). |
| M-4 event | **reproduced** | `system` → `Event`. |
| M-5 compaction re-home | **reproduced (strong)** | `thread_of` resolves a parent that is a known boundary through `ctx.compaction_bridges` → the pre-compaction tail. I traced it: post-message `parent=boundary` → `bridges[boundary]=tail` → `Thread::child(tail)`, skipping the Event boundary. Correct. |
| M-6 disposition + kinds | **reproduced** | exhaustive `match` intact; envelope split by kind; 9 sidecars unchanged. |
| M-7 Debug redaction + kind | **reproduced** | body absent from `{:?}`, `kind` shown. |
| M-8 Event kept + floor | **reproduced (decision)** / cargo attested | KEEP `system`→Event (sound, below); synthetic fixtures; `unsafe`-forbid holds; clippy/fmt exit-0 attested. |

Cargo gates (build, test 22+2, clippy pedantic, fmt) — attested; need an operator
1.85+ run to flip → `reproduced` and set **B-3 → done**.

## Event-retention decision — concur

CC's KEEP call is correct and well-argued: non-lossy is the crate's spine (every
record has a `raw_ref`); *marking* (this slice) and *embed-filtering* (arc03) are
separate jobs; Events are queryable signal. Dropping telemetry at ingest would be
the one place normalization isn't reversible. Agreed — arc03 owns the embed filter.

## Bubble-up dispositions

**Load-bearing finding — normalization now has a session-assembly phase.** The real
data (boundary holds `logicalParentUuid`; the post-compaction message points at the
*boundary*) means threading can't be resolved from a record's own bytes — a
session-scoped pre-pass (`collect_compaction_bridges`) is required first. CC modeled
it cleanly: a pure pre-pass → `CodeContext.compaction_bridges`, keeping
`normalize_code_record` per-record-but-session-aware. **This is a genuine refinement
to the normalizer contract**, recorded in arc-plan v1.7. Dispositions:
- **slice04 (Desktop):** its branch trees are cross-record too → same "assemble the
  session, then resolve threading" seam. slice04's slice-doc must budget for a
  session-assembly step (its per-record fn takes conversation context).
- **slice05 (dedup/merge):** operates at session/corpus scope inherently — may share
  the assembly step.
- **Ingest caller (arc04):** must run the pre-pass; a caller that skips it gets
  *un-re-homed* threading (boundaries left in the chain) — degrades, doesn't crash.
  Flag in the ingest API when built.

**Uncertainty 1 — one-level re-home (chained compactions).** `collect_compaction_bridges`
resolves a boundary to its immediate tail, not through a chain of boundaries. CC
confirmed boundaries bridge to real tails in observed data but didn't prove they
never nest. **Disposition: tracked, deferred with re-entry** — verify against a real
*multiply-compacted* session (long sessions exist per slice01's 677k-preToken
compactions); if chaining is ever found, make the pre-pass resolve transitively
(follow the map to a non-boundary — cheap). Low likelihood; not blocking.

**Uncertainty 2 — `kind_of`'s `_ => Authored`.** Correct only because the caller's
`match` routes just the 4 envelope types here (control-flow-guarded, not
type-guarded). **Disposition: acceptable as-is** (the invariant holds); an optional
future hardening is to pass an explicit envelope-type set. Honest flag by CC; not a
defect.

## Gate

**slice03 proposed-closed.** Structure/logic reproduced by CDC; cargo exit-code rows
need an operator 1.85+ run → **B-3 → done**. Findings recorded (session-assembly →
arc-plan v1.7, informs slice04/05/ingest; two uncertainties tracked). No defects.
