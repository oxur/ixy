# arc02 — classification (arc plan)

> **The first implementation arc** — real Rust lands in `ixy-core`. CC implements,
> CDC plans + verifies; **rust-guidelines** applies (types-first, `thiserror`,
> `#[non_exhaustive]`, redacted `Debug` on any secret/PII-bearing field). Planned
> against `../arc01-discovery/corpus-map.md` (the schema source of record) and
> `../design-doc.md`. **Status:** active, slice breakdown at one-line altitude;
> per-slice open sets written when each slice becomes active (*plan late, plan deep*).

## Capability

A single **normalized record model** that reconciles Claude Code + Claude Desktop
into one uniform representation, plus a **classifier/normalizer** that transforms a
raw record from *either* source into it — so everything downstream (arc03 analysis,
arc04 storage, arc05 indices) builds on one record, not two source schemas. Includes
the sparse-union **provenance** model, the **identity + dedup** keys, and the
**monotonic-merge** semantics (a conversation gone from a newer export is kept, not
deleted). Output: Rust types + normalizers in `ixy-core`, with `raw_ref` back to
bedrock so normalization is never lossy.

## Slice breakdown (dependency-ordered, one-line scope)

| Slice | Scope | Load-bearing for | Open questions (resolve in slice-doc) |
|-------|-------|------------------|----------------------------------------|
| **slice01 — record model** | `NormalizedMessage` + `Block` (text/thinking/tool_use/tool_result/meta) + `Role` + `Provenance` (sparse) + `Thread` types in `ixy-core`; invariants + tests. | 02–05 | secret/PII redaction in `Debug` (API-18); `#[non_exhaustive]` on the block/role enums |
| **slice02 — Code normalizer (+ time-model revision)** | **First:** revise the record time model — replace the single `timestamp` with two flat fields `created`/`updated`, each a **`jiff` UTC instant** (parsed; Code sets `updated = created`). **Then:** Code JSONL record → `NormalizedMessage`; disposition all 13 types (message vs metadata vs drop); threading (`uuid`/`parentUuid` + `logicalParentUuid`). | slice03, slice04, arc03 | which sidecar types become metadata vs dropped |
| **slice03 — message classification** *(inserted, v1.6)* | Add `MessageKind {Authored, Context, Event}` to `NormalizedMessage`; reclassify the Code normalizer (`user`/`assistant`→Authored, `attachment`→Context, `system`→Event) + **re-home** the `compact_boundary` `logicalParentUuid` bridge onto the post-compaction message. | slice04–06, arc03 | Event retention (drop pure telemetry vs keep as metadata?); how threading crosses a re-homed/eventized boundary |
| **slice04 — Desktop normalizer** *(was slice03)* | Desktop conversation/message → `NormalizedMessage` (kinded: authored turns + `attachment`→Context); `sender`→role, content-array→blocks, **sentinel-root** detection, tree/branch handling; `with_updated` for `updated_at`. **Budget a session-assembly seam** (slice03 finding): resolve tree threading *after* assembling the conversation, mirroring Code's compaction pre-pass. | slice05, arc03 | **canonical reading path** for branch trees (latest-leaf? keep all?) |
| **slice05 — identity + dedup + monotonic merge** *(was slice04)* | id scheme (source + uuid, no cross-source collision); superset-merge on `(uuid, updated_at)`; monotonic-across-exports (deletion inversion vs odm). | arc03, arc04 | represent source in the id; merge conflict resolution |
| **slice06 — non-message elements** *(was slice05)* | Projects, Memories, Code sidecars (`history.jsonl`, titles) — model as normalized entities or exclude, with rationale. | arc03 | index-or-exclude each, with rationale |

Sizing: each is one-context (types; per-source normalizer; dedup logic; element
modeling). slice02/03 are symmetric (one per source) and share slice01's types.

## Dependencies

- **Consumes:** `arc01-discovery/corpus-map.md` (the normalized-record sketch §3b, the
  provenance table §3a, the per-source schemas §2, the open questions §4).
- **Leaves for later:** arc03 (analysis) gets a real normalized corpus to profile;
  arc04 (storage) gets the record model to persist; arc05 gets uniform records to index.

## Arc Ledger

> Opens now with class-(b) composition rows from the capability; accrues class-(a)
> slice-closed + class-(c) bubble-up rows as slices close. Class-(b) rows are
> **reproduced at arc scale** — an end-to-end normalize demonstration on real sample
> records, never inherited from the slices. Closes in `arc02-classification/closing-report.md`.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| B-1 | slice01 (record model) closed | ptr: slice01 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure/invariants + operator cargo run (build ✓ / test ✓ 7+2 / clippy pedantic -D warnings ✓); `fmt --check` attested (paste typo). slice01 CLOSED | gated 2026-06-30 |
| B-2 | slice02 (Code normalizer) closed | ptr: slice02 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure+logic + operator cargo run (build ✓ / test ✓ 17+2 / clippy pedantic -D warnings ✓ / fmt --check ✓). slice02 CLOSED | gated 2026-07-01 |
| B-3 | slice03 (message classification) closed | ptr: slice03 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure/logic + operator cargo run (build ✓ / test ✓ 22+2 / clippy pedantic -D warnings ✓ / fmt ✓). slice03 CLOSED | gated 2026-07-01 |
| B-4 | slice04 (Desktop normalizer) closed | ptr: slice04 cdc-verification | correctness | arc-plan | open | attested: CC 8/8; CDC reproduced structure/logic (`slice04-desktop-normalizer/cdc-verification.md`); cargo exit-codes pending operator. **CDC finding: MSRV inaccurate (let-chain needs ≥1.88, manifest says 1.85) — see v1.9** | → done when cargo gates reproduce |
| B-5 | slice05 (identity/dedup/merge) closed | ptr: slice05 cdc-verification | correctness | arc-plan | open | attested: CC 8/8; CDC reproduced structure/logic (`slice05-identity-dedup-merge/cdc-verification.md`); cargo exit-codes pending operator | → done when cargo gates reproduce |
| B-6 | slice06 (non-message elements) closed | ptr: slice06 cdc-verification | correctness | arc-plan | open | | attested |
| B-7 | **Compose:** a real Code record AND a real Desktop message both normalize to the same `NormalizedMessage` type end-to-end | arc-scale demo: normalize sample records from each source | serious | arc-plan | open | | reproduce at arc scale |
| B-8 | **Compose:** provenance sparse-union is faithful per source (Code fills model/cwd/version; Desktop fills account; each leaves the other's fields `None`) | arc-scale demo: inspect normalized provenance from each source | serious | arc-plan | open | | reproduce at arc scale |
| B-9 | **Compose:** dedup/monotonic-merge — an overlapping re-export yields a superset-merge (no dupes, no deletions) | arc-scale demo: normalize two overlapping exports; assert merge | serious | arc-plan | open | | reproduce at arc scale |
| B-10 | **Compose:** normalization is non-lossy — every record carries a `raw_ref`; bedrock is recoverable | arc-scale demo: round-trip a sample record to its raw bedrock | serious | arc-plan | open | | reproduce at arc scale |
| B-11 | **Compose:** the full corpus-map taxonomy is dispositioned (all 13 Code types, all Desktop block types, sentinel roots, branches) + `MessageKind` assigned (authored/context/event) | arc-scale: coverage check vs corpus-map §2 + kind | serious | arc-plan | open | | reproduce at arc scale |
| B-12 | bubble-up findings dispositioned | ptr: arc-plan change-log | correctness | bubble-up | open | | accrues as slices close |

## Method

Ledger per slice; CC implements in Rust (rust-guidelines), CDC verifies every row;
cargo rows (`fmt`/`clippy -D warnings`/`test`) via CI or local 1.85+. Five-iteration
cap. Slice closes bubble up here (Part IV); the arc closes with its own
`closing-report.md` + composition check + independent gate (Part V).

## Version History

### v1.10 — 2026-07-02
**slice05 (identity + dedup + monotonic merge) proposed-closed.** CC implemented (8/8
attested; `corpus.rs` — `MessageKey` + a one-rule `Corpus` merge from which idempotent /
newer-wins / monotonic / union all follow); CDC reproduced structure/logic
(`slice05-identity-dedup-merge/cdc-verification.md`); cargo exit-code rows pending operator.
B-5 attested-pending-CI. **Deferred session-assembler question RESOLVED — no unification**
(merge is per-`MessageKey`, not a third session-assembly consumer; the `fs_index` "extract
only on a real third use" discipline pays off). Uncertainties acceptable: tiebreak
order-dependence (theoretical, documented), unordered `Corpus` (arc03 concern).
**MSRV is now an arc-close blocker:** task #16 (workspace needs ≥1.88 from slice04's
let-chain vs declared `1.85`) must land **before** the arc close — the composition demo
(B-7…B-11) is reproduced-at-arc-scale and must actually run on the declared toolchain.
arc02 at **5/6**; slice06 (Projects/Memories) remains. Surfaced by: slice05 closing-report +
CDC verification.

### v1.9 — 2026-07-02
**slice04 (Desktop normalizer) proposed-closed.** CC implemented (8/8 attested; `desktop.rs`
+ a shared `content.rs` block mapper so Code/Desktop can't drift); CDC reproduced
structure/logic (`slice04-desktop-normalizer/cdc-verification.md`); cargo exit-code rows
pending operator. B-4 attested-pending-CI. **Composition milestone:** both sources now
normalize to `NormalizedMessage` via symmetric normalizers sharing NormalizeError / slice01
types / MessageKind / content.rs. Canonical-path: **KEEP-ALL** branches (`BranchId`-tagged;
latest-leaf deferred to arc03) — CDC concurs.

**CDC finding (workspace-level) — MSRV inaccurate.** `desktop.rs` uses a **let-chain**
(stabilized Rust **1.88**, edition 2024), but the workspace declares `rust-version = "1.85"`;
the crate needs ≥1.88 and will **not** build on 1.85. The 1.85 floor was asserted, never
reproduced (every gate ran on a newer toolchain). **Recommend:** bump `rust-version` to
`"1.88"` (accurate + simplest) *or* refactor the let-chain to hold 1.85, **and add an
MSRV-verify step** (pinned-toolchain CI / `cargo-msrv verify`) so the claim is reproduced.
Arc-scope (workspace manifest).

Dispositioned: **session-assembler unification** deferred to slice05 (YAGNI at two callers;
extract only if a third real use appears — the `fs_index` lesson); `tool_use_id` link → arc03;
`BranchId` fork-heads acceptable (tree intact via `parent_id`); unknown-`sender`→Human
acceptable (real set closed to {human,assistant}). Surfaced by: slice04 closing-report + CDC
verification.

### v1.8 — 2026-07-01
**slice03 CLOSED** (operator cargo run reproduced build / test 22+2 / clippy pedantic / fmt;
**B-3 → done**). arc02 at 3/6 slices closed. Next: slice04 (Desktop normalizer), which
carries the session-assembly seam (v1.7) and surfaces the canonical-reading-path decision.

### v1.7 — 2026-07-01
**slice03 (message classification) proposed-closed.** CC implemented (8/8 attested); CDC
reproduced structure/logic (`slice03-message-classification/cdc-verification.md`); cargo
exit-code rows pending operator run. B-3 attested-pending-CI. Event-retention: **KEEP**
`system`→Event (non-lossy; arc03 owns the embed filter) — CDC concurs.
**Load-bearing finding — normalization has a session-assembly phase.** Real compaction data
(the `compact_boundary` holds `logicalParentUuid`; the post-compaction message points at the
*boundary*) means threading can't be resolved from a record's own bytes — a session-scoped
pre-pass (`collect_compaction_bridges` → `CodeContext.compaction_bridges`) runs first, then
per-record normalization is session-aware. **Budgeted:** slice04 (Desktop branch trees —
same assemble-then-thread seam; noted in its breakdown row), slice05 (merge is
session/corpus-scope), and the arc04 ingest caller (must run the pre-pass; skipping it
degrades threading, doesn't crash). Uncertainties tracked: (1) one-level re-home — verify vs
a multiply-compacted session, harden to transitive if found; (2) `kind_of`'s `_ => Authored`
is control-flow-guarded (acceptable). Surfaced by: slice03 closing-report + CDC verification.

### v1.6 — 2026-07-01
**slice02 CLOSED** (operator cargo run reproduced build / test 17+2 / clippy pedantic /
fmt; **B-2 → done**). **Structure change (operator-confirmed):** inserted **slice03 —
message classification** (the `MessageKind` marker + Code reclassification + `compact_boundary`
bridge re-home from v1.5's decision); **renumbered** Desktop → slice04, dedup → slice05,
non-message elements → slice06. Arc-ledger class-(a) rows renumbered (new **B-3** = message
classification; old B-3…B-5 → **B-4…B-6**); composition rows old B-6…B-10 → **B-7…B-11**
(B-11 gains a kind-assignment clause); bubble-up old B-11 → **B-12**.
> **Bridge note.** Any citation written before v1.6 to a B-row ≥ B-3 or a slice ≥ slice03
> must be re-read against the current table — resolve by *description*, not number. First
> insert in arc02; if a second arises, switch to stable row IDs (odm's lesson).

### v1.5 — 2026-07-01
**Envelope-classification DECIDED** (operator confirmed CDC's finding-1 recommendation).
The retrievable message stream = **authored turns** (`user`→Human, `assistant`→Assistant);
**`attachment`** = retrievable **context** (kept, marked — not an authored turn);
**`system`** = a **metadata/event** channel, **not embedded**, with `compact_boundary`'s
`logicalParentUuid` bridge **re-homed** onto the post-compaction message's threading.
Supersedes v1.4's OPEN decision.

**Landing plan (proposed — pending operator confirm of the *structure*):** a new slice
carries (a) a lightweight model marker `MessageKind {Authored, Context, Event}` on
`NormalizedMessage`, (b) Code-normalizer reclassification (`system`→Event, `attachment`→
Context) + bridge re-home, so (c) the Desktop normalizer targets the kinded model from the
start. This inserts *before* Desktop → renumber Desktop/dedup/elements (slice03→04→05→06)
and the B-ledger rows. **Alternative:** fold the model refinement into the Desktop slice
(no renumber, larger slice). CDC leans the dedicated inserted slice (cleaner; keeps Code's
fix out of the Desktop slice) — one renumber is acceptable (odm precedent), but it's the
operator's structural call.

### v1.4 — 2026-07-01
**slice02 (Code normalizer + jiff time model) proposed-closed.** CC implemented (10/10
attested); CDC reproduced structure + logic from source
(`slice02-code-normalizer/cdc-verification.md`); cargo exit-code rows pending CI/operator.
B-2 attested-pending-CI.

**OPEN DECISION — "envelope ≠ conversational message" (finding 1, operator's call).**
`system` (telemetry: turn_duration/api_error; structural: compact_boundary) and
`attachment` (injected context) are provenance-bearing but not *authored turns*; mapping
them to `NormalizedMessage` yields empty/`Meta`-only records that would pollute the arc03
embed stream. **CDC recommendation:** the retrievable message stream = authored turns
(`user`→Human, `assistant`→Assistant); **`attachment`** = keep as retrievable *context*
(real injected content) but marked/kinded so arc03 can choose to embed or not; **`system`**
= a metadata/event channel, **not** a message (telemetry excluded from embedding), with
`compact_boundary`'s `logicalParentUuid` bridge **re-homed** onto the post-compaction
message's threading (finding 1a). **Wants an operator decision before slice03** (which
shares the attachment question) and certainly before arc03. If adopted, spawns a small
remediation to slice02's classification — routed as a new slice, not "slice02.1".

Dispositioned: **finding 2** (`Role::Tool` unreachable from Code/Desktop → keep,
`#[non_exhaustive]`; revisit for removal at arc close); **finding 3** (`tool_use_id`↔`id`
link dropped → deferred to arc03; `raw_ref` preserves recoverability, so add link ids only
if arc03 indexes tool chains). **slice03 handoff notes** (reuse `NormalizeError`;
`with_updated` for Desktop `updated_at`; sentinel-root detection; simpler role map) carried
into slice03's plan. Surfaced by: slice02 closing-report bubble-up + CDC verification.

### v1.3 — 2026-06-30
**Timestamp design decision recorded** (surfaced by slice01's bubble-up + CC's escalation
that a decision the normalizers would invalidate must be made *before* them). The record's
single opaque `timestamp` becomes **two flat fields — `created` and `updated` — each a
parsed `jiff` UTC instant**, not a string. Rationale: the sources use different
fractional-second precision (Code ms, Desktop µs), so lexicographic string comparison
mis-orders across sources; parsing to instants makes merge/ordering correct. Code sets
`updated = created` (not edited); Desktop parses `created_at`/`updated_at`; **slice04
merges on `updated`**. Parsing is fallible (`thiserror` variant); original strings stay
recoverable via `raw_ref` (non-lossy holds). Crate: **`jiff`** (operator decision). This
lands as the **opening scope of slice02** — not a slice01 reopen. **Supersedes** v1.1's
"deferred to slice03/04" disposition of this finding (decision now made, not deferred).

### v1.2 — 2026-06-30
**slice01 CLOSED; B-1 → done.** Operator ran the cargo suite (1.85+): build ✓, test ✓
(7 unit + 2 doctest), clippy `--all-targets -D warnings` pedantic ✓ — reproducing the
build/test/clippy rows. `fmt --check` taken on CC attestation (operator paste's final
command typo'd `--checkk`; formatting-only, re-runnable). With CDC's structural
reproduction, slice01 is closed. Next: slice02 (Code normalizer).

### v1.1 — 2026-06-30
**slice01 (record model) proposed-closed.** CC implemented `ixy-core` (10/10 rows
attested); CDC reproduced structure + invariants from source
(`slice01-record-model/cdc-verification.md`); cargo exit-code rows pending CI/operator
(no sandbox toolchain). B-1 attested-pending-CI. **Bubble-up dispositioned — the
`Timestamp` refinement (load-bearing):** the record carries one opaque timestamp, but
Desktop has `created_at`/`updated_at` and slice04 merges on `updated_at` (corpus-map §4).
**Deferred to slice03/slice04** (tracked; re-entry: the record must carry `updated_at`
and support a newer-than comparison before slice04). No slice-breakdown change. Surfaced
by: slice01 closing-report bubble-up + CDC verification.

### v1.0 — 2026-06-30
Initial arc plan, drafted from `corpus-map.md` on arc02 activation. Five slices
(record model → Code normalizer → Desktop normalizer → identity/dedup/merge →
non-message elements); arc ledger opened (B-1…B-11). Breakdown at one-line altitude
per *plan late, plan deep*. **Proposed — pending operator confirmation of the
decomposition + which slice to start.**
