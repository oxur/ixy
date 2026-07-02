# arc02 · slice02 — Code normalizer — CDC verification

**Seat:** CDC (independent verifier). **Date:** 2026-07-01. **Verifies:** CC's
closing ledger (C-1…C-10, all `attested`) against the actual source (`code.rs`,
`error.rs`, `message.rs`). **Verdict:** **implementation reproduced by reading;
correct per the current spec.** Cargo exit-code rows attested, pending operator/CI
(no sandbox toolchain — same posture as slice01). No defects. The big bubble-up is
a real arc02 decision, surfaced below.

## Method / limit

No `cargo` in the Cowork sandbox, so: structural + logic rows **reproduced by
reading the code and the tests**; the four cargo *exit codes* (build, test 17+2,
clippy pedantic, fmt) are **attested**, pending an operator/CI 1.85+ run.

## Per-row verdict

| Row | CDC | Note |
|-----|-----|------|
| C-1 time model | **reproduced** | `message.rs`: `created`/`updated: jiff::Timestamp`; `new()` sets `updated=created`; `with_updated()` present; string `Timestamp` gone from `ids.rs` + re-export; jiff 0.2 in workspace deps. |
| C-2 tolerant deser | **reproduced** | `RawRecord` all-`Option` + serde ignores unknowns + `#[serde(other)] Unknown`; the unknown-fields test exercises it. |
| C-3 role mapping | **reproduced** | `role_of` prefers `message.role`, falls back to `type`; test covers 4. (See finding 1 re system/attachment.) |
| C-4 block mapping | **reproduced** | `block_from_value` → text/thinking/tool_use/tool_result; unknown→`Meta`; field names grounded against real corpus (not committed). |
| C-5 provenance | **reproduced** | cwd/model/session/config_root/machine mapped; `account` `None`. |
| C-6 threading + bridge | **reproduced** | `parent_uuid.or(logical_parent_uuid)`; compaction test asserts bridged child, not root. |
| C-7 timestamp | **reproduced** | jiff parse; good→created==updated; bad→`Timestamp`; missing→`MissingField`. |
| C-8 all 13 dispositioned | **reproduced (strong)** | exhaustive `match` over `RecordType`, no `_` → a new type fails to compile; 4→Message, 9→named `CodeSidecar`, unknown→`UnknownType`. |
| C-9 raw_ref | **reproduced** | built unconditionally in `envelope_to_message`; `Source::Code`, `file#uuid`. |
| C-10 synthetic + floor | **reproduced (fixtures)** / cargo attested | read the fixtures — all synthetic inline JSONL, no real content; `unsafe`-forbid holds; clippy/fmt exit-0 attested. |

Silent-drop check: 10/10, none. Synthetic-fixtures privacy rule: **held** (verified
by reading). CC's grounding of block field-names against the real corpus (without
committing content) is exactly the right move.

## Bubble-up dispositions

**Finding 1 — "envelope ≠ conversational message" → a real arc02 DECISION (operator's).**
`system` (telemetry: turn_duration/api_error; structural: compact_boundary) and
`attachment` (injected context) are provenance-bearing but *not authored turns*.
Mapping them to `NormalizedMessage` yields role=System messages with a lone `Meta`
block or **zero blocks** — noise for the arc03 embed stream. CC implemented per the
corpus-map spec and flagged rather than deviating — correct. **This is not slice02's
call to make; it needs an arc02 decision, ideally before slice03 (which shares the
"is an attachment a message?" question) and certainly before arc03 (embedding).**
Recorded as an OPEN decision in arc-plan v1.4; see my recommendation there. **Not a
slice02 defect** — slice02 did what it was spec'd to do.

**Finding 1a — `compact_boundary` is both content and threading glue.** If system
stops being a message (per the decision), the `logicalParentUuid` bridge must
**re-home** onto the post-compaction message's threading, not the boundary record.
Whoever resolves finding 1 must handle this — flagged so it isn't lost.

**Finding 2 — `Role::Tool` unreachable from Code.** Tool calls/results are *blocks*,
not turns; Desktop `sender` is human/assistant only, so it's currently unreachable
from *both* sources. **Disposition: keep** (`#[non_exhaustive]`; cheap; may serve a
future source), **revisit for removal at arc02 close** if still dead. Not a defect.

**Finding 3 — lost `tool_use_id`↔`id` link.** `Block::ToolUse`/`ToolResult` drop the
ids that pair a call with its result within a turn — may matter for arc03 if tool
chains are retrieved. **Disposition: deferred to arc03** with re-entry: *if* arc03
indexes tool chains, add the link ids to the tool blocks. The raw ids remain
recoverable via `raw_ref` → bedrock meanwhile (non-lossy), so nothing is lost — only
not surfaced in the model yet. Avoids gold-plating before a confirmed need.

**Finding 4 — slice03 handoff notes** (reuse `NormalizeError`; `with_updated` for
Desktop `updated_at`; sentinel-root detection; simpler role mapping). Accurate;
carried into slice03's plan.

## Gate

**slice02 proposed-closed.** Structure/logic reproduced by CDC; cargo exit-code rows
need an operator/CI 1.85+ run to flip `attested → reproduced` and set arc ledger
**B-2 → done** (same as slice01's close). Finding 1 is an OPEN arc02 decision (does
not block slice02's close; does want resolving before slice03/arc03). Findings 2–3
dispositioned + tracked; no defects.
