# CC assignment — arc02 · slice03: message classification

You are **CC** (implementer). Load the **collaboration-framework** and
**rust-guidelines** (`11-anti-patterns.md`, `05-type-design.md`,
`03-error-handling.md`). Ledger discipline; CDC + operator/CI verify.

## Why this slice

arc-plan v1.5 decided: the retrievable message stream = **authored turns**;
`attachment` = **context** (kept, marked); `system` = **event/metadata** (not
embedded). slice02 currently maps all 4 envelope types to plain messages. This
slice adds the marker and reclassifies — *before* the Desktop normalizer (slice04)
so it targets the kinded model from day one. Spec: `slice-doc.md`; rows:
`ledger.md` (M-1…M-8).

## The job

1. **Model** — add `MessageKind { Authored, Context, Event }` (`#[non_exhaustive]`,
   `pub`, derive the usual) to `ixy-core`, plus a `kind` field + `#[must_use]`
   accessor on `NormalizedMessage`. Decide the constructor ergonomics (e.g. `new()`
   defaults to `Authored` + a `with_kind()`, or `kind` as a `new()` arg — your call,
   keep clippy `too_many_arguments` happy). Update slice01/02 tests + doctests.
   `Debug` shows `kind` (non-secret) and still redacts bodies.

2. **Code reclassification** (`code.rs`, `envelope_to_message`):
   - `user`/`assistant` → `Authored`
   - `attachment` → `Context` (keep the message + its `Meta` block)
   - `system` → `Event`

3. **Compaction bridge re-home** — today `compact_boundary` (a `system` record)
   becomes a *child* via `logicalParentUuid`. Now it's an `Event`. The bridge must
   ensure the **post-compaction authored message threads across the boundary** to
   the pre-compaction tail. **Verify the real threading shape first**
   (in-trust-domain, like you did for block field-names): does the post-compaction
   message's `parentUuid` point at the boundary, or is it null with the boundary
   holding the `logicalParentUuid`? Implement per what the real data shows; commit
   only synthetic fixtures.

4. **Event-retention question** (slice-doc): keep `system` as `Event` (non-lossy,
   never embedded) vs drop pure telemetry. Recommendation: keep. State your call +
   rationale in the closing report.

## rust-guidelines / privacy

`#[non_exhaustive]` on `MessageKind`; no `unsafe`; `thiserror` for any new fallible
path; `clippy --all-targets -D warnings` (pedantic) + `fmt` clean. **Synthetic
fixtures only** — no real conversation content committed.

## Reporting (ledger discipline)

1. Evidence at `attested` per row (commit + Verify output).
2. **Per-row walk** in `closing-report.md`; no prose summaries.
3. **Bubble-up to arc02** (Part IV): did this slice deliver the kinded model; what
   the compaction re-home revealed about real threading; the Event-retention call;
   anything slice04 (Desktop) should know (Desktop has no `system` → only
   Authored + attachment→Context); the silent-drop diff.
4. Name uncertainty; no silent drops — all 8 rows dispositioned.

## Out of scope

Desktop normalizer (slice04), dedup/merge (slice05), non-message elements
(slice06), and the arc03 *embed-time* filter by kind (this slice marks; arc03
filters). Don't build those.
