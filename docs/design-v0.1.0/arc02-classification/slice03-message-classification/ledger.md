# arc02 · Slice 03: message classification

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| M-1 | `MessageKind {Authored, Context, Event}` (`#[non_exhaustive]`) + `kind` field/accessor on `NormalizedMessage`; slice01/02 tests updated; build clean | `cargo build`; grep the enum + field | serious | arc-plan v1.5 | done | attested: `MessageKind` (`#[non_exhaustive]`) in `taxonomy.rs`, re-exported; `kind` field + `kind()` accessor + `with_kind()` on `NormalizedMessage` (defaults `Authored`); slice01 doctest/tests + slice02 `ctx()` updated; `cargo build` exit 0. | model marker |
| M-2 | Code `user`/`assistant` → `Authored` | `cargo test *_kind_authored` | serious | slice-doc | done | attested: `code_kind_authored` passes (both types → `Authored`). `kind_of` maps user/assistant → `Authored`. | |
| M-3 | Code `attachment` → `Context` (kept; `Meta` block(s) preserved) | `cargo test *_kind_context` | serious | slice-doc | done | attested: `code_kind_context` — `attachment` → `Context` AND its `Meta{kind:"attachment"}` block preserved (kept, not dropped). | injected context, not a turn |
| M-4 | Code `system` → `Event` | `cargo test *_kind_event` | serious | slice-doc | done | attested: `code_kind_event` — `system` (turn_duration) → `Event`. | telemetry/structural |
| M-5 | Compaction bridge **re-homed**: a post-compaction authored message threads across the boundary to the pre-compaction tail (real shape confirmed in-trust-domain) | `cargo test *_compaction_rehome` | serious | arc-plan v1.5 | done | attested: `code_compaction_rehome` passes. **Real shape confirmed in-trust-domain**: boundary `parentUuid=null`+`logicalParentUuid=<tail>`, post-message `parentUuid=<boundary>`. Re-home needs a **session-level** `compaction_bridges` map (`collect_compaction_bridges` pre-pass) → post-message threads to `pre-tail`, skipping the Event boundary. | the fiddly bit |
| M-6 | All 13 types still dispositioned; 4 envelope split {user/assistant→Authored, attachment→Context, system→Event}; 9 sidecars unchanged; none dropped | `cargo test code_disposition_*` (extended) | serious | slice-doc | done | attested: `code_disposition_all_13_types` extended — envelope loop asserts each kind (assistant/user→Authored, attachment→Context, system→Event); 9 sidecars unchanged; match still exhaustive (no `_`). | no regression |
| M-7 | `Debug` still redacts bodies; `kind` shown (non-secret) | `cargo test debug_redacts` (extended) | correctness | slice-doc | done | attested: `debug_redacts` extended — asserts secret body absent AND `kind`/`Authored` present in `{:?}`. `Debug` gained a `kind` field. | API-18 holds |
| M-8 | Event-retention question answered in closing report; synthetic fixtures only; `clippy -D warnings` + `fmt` clean; no `unsafe` | inspect; run clippy/fmt; `grep unsafe`=none | serious | slice-doc | done | attested: **decision = KEEP** `system` as `Event` (non-lossy, marked non-embeddable), rationale in closing report §Event-retention. All fixtures synthetic; `clippy --all-targets -- -D warnings` (pedantic) exit 0; `fmt --check` exit 0; 0 `unsafe`. | quality floor |

## What Worked

- **Verified the real threading shape before coding the re-home.** The cc-prompt
  posed it as an either/or; the corpus answered *neither cleanly* — the boundary
  holds the `logicalParentUuid` and the post-compaction message points *at the
  boundary*. Checking first turned a guess into the actual (session-scoped) design.
- **`with_kind()` default-`Authored` builder** kept `new()` at 7 args (no
  `too_many_arguments`) and made the normalizer's reclassification a one-liner.
- **`..Default::default()` on `CodeContext`** absorbed the new `compaction_bridges`
  field without breaking slice02's call sites — future fields won't either.
- **Gated the bridge map on `logicalParentUuid` presence** (not a `subtype`
  string) — robust to drift and needs no extra parsed field.
- **Clippy pedantic clean first run again.**

## Closure

**Closed 2026-07-01.** Verified by: CDC (`cdc-verification.md`, structure/logic reproduced —
re-home traced correct) + operator cargo run (build ✓, test ✓ 22 unit + 2 doctest, clippy
pedantic -D warnings ✓, fmt --check ✓).
Rows: 8. Done: 8. Deferred: 0. No-op: 0.
Evidence strength: **all 8 rows reproduced** (CDC structure/logic + operator cargo gates).
**slice03 CLOSED; B-3 → done.**
