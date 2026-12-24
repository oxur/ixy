# arc02 · slice03 — message classification (slice doc)

## Goal

Land the arc-plan v1.5 envelope-classification decision: give `NormalizedMessage`
a `MessageKind` marker, reclassify the Code normalizer accordingly, and **re-home**
the `compact_boundary` threading bridge — so the message stream distinguishes
authored turns from injected context from telemetry/structural events, and arc03
can embed the right subset. Inserted before the Desktop normalizer so slice04
targets the kinded model from the start.

Designed against arc-plan v1.5/v1.6 + slice02's `code.rs`. **rust-guidelines**
governs. CC implements; CDC verifies.

## Scope

**In:**

1. **Model:** add `MessageKind { Authored, Context, Event }` (`#[non_exhaustive]`)
   and a `kind` field + accessor on `NormalizedMessage`. Update slice01/02
   tests/doctests to the new shape. `Debug` shows `kind` (non-secret).
2. **Code reclassification** (`code.rs`):
   - `user`/`assistant` → `Authored`.
   - `attachment` → `Context` (kept as a message; its `Meta` block(s) preserved).
   - `system` → `Event`.
3. **Compaction bridge re-home:** today `compact_boundary` becomes a *child* via
   `logicalParentUuid`. Now it's an `Event`; the bridge must instead ensure the
   **post-compaction authored message threads across the boundary** to the
   pre-compaction tail — verify the real threading shape in-trust-domain first
   (as slice02 did for block field-names), then implement + test.

**Out:** Desktop normalizer (slice04); dedup/merge (slice05); elements (slice06);
the *embed-time* filtering by kind (arc03 — this slice only *marks*, doesn't filter).

## Open question (resolve in this slice)

**Event retention:** keep `system` telemetry as `Event` messages (queryable
metadata, never embedded) vs drop pure telemetry (`turn_duration`) entirely.
Recommendation: **keep** (non-lossy; mark non-embeddable), so nothing is silently
discarded and arc03 owns the embed filter. Confirm in the closing report.

## Test-data rule

Synthetic/redacted fixtures only. CC may read the real corpus in-trust-domain to
confirm the compaction threading shape, but commits only synthetic fixtures.

## Verification approach

CC implements + self-closes (`attested`); CDC reproduces structure/logic by
reading + reasons over the synthetic tests; operator/CI runs the cargo gates →
`reproduced`.

## Exit criteria

All ledger rows final; every message carries a `MessageKind`; the 4 envelope types
split correctly (user/assistant→Authored, attachment→Context, system→Event); the
9 sidecars unchanged; the compaction bridge re-homed with a test that a
post-compaction message threads across the boundary; `cargo test`/`clippy -D
warnings`/`fmt` clean.
