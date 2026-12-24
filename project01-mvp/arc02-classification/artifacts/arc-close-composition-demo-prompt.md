# CC assignment — arc02 arc-close: composition demo (B-7…B-11)

You are **CC** (implementer). This is **not** a slice — it's the **arc02
composition demonstration**, the reproduced-at-arc-scale evidence the arc close
needs. Per LEDGER-DISCIPLINE §B, the arc's class-(b) rows (B-7…B-11) must be
demonstrated **end-to-end**, never inherited from the per-slice tests. Load the
**collaboration-framework** + **rust-guidelines**.

## Deliverable

One integration test — `crates/ixy-core/tests/composition.rs` — that drives the
**public** `ixy-core` API end-to-end and asserts the five composition properties.
**Synthetic fixtures only** (small inline Code JSONL + Desktop JSON + entity JSON —
no real conversation content). Uses only the public surface: `normalize_code_record`
+ `CodeContext` + `collect_compaction_bridges`, `normalize_desktop_conversation`,
`Corpus`, `extract_project` / `extract_memory` / `extract_session_meta`.

## The scenario to build (synthetic)

1. **A Code batch** (JSONL lines) exercising kind variety + the bridge:
   - a `user` and an `assistant` record (with `cwd` + `message.model`) → **Authored**;
   - a `system` record → **Event**; an `attachment` record → **Context**;
   - a `compact_boundary` (`parentUuid:null`, `logicalParentUuid:<tail>`) + a
     post-compaction `assistant` whose `parentUuid` is the boundary;
   - a couple of sidecars (`ai-title`, `pr-link`) + an excluded one (`last-prompt`
     or a transient-state type), each paired with a `sessionId`.
   Run `collect_compaction_bridges` → `CodeContext`, then `normalize_code_record`
   per line; collect the `CodeOutcome::Message`s and the `(SessionId, CodeSidecar)`
   pairs.
2. **A Desktop conversation** (JSON) with an `account`, two `human`/`assistant`
   messages (with `created_at`/`updated_at`), and a branch → all **Authored**.
   `normalize_desktop_conversation` → its messages.
3. **Entities**: synthetic `projects/*.json`, `memories.json`, and the Code sidecar
   pairs → `extract_project` / `extract_memory` / `extract_session_meta`.

## The assertions (map each to its B-row)

- **B-7 — both sources → one type in one corpus.** Build a `Corpus` from the Code +
  Desktop messages; assert it contains messages with `Source::Code` **and**
  `Source::Desktop`, all `NormalizedMessage`.
- **B-8 — sparse-union provenance faithful across sources (in one demo).** A Code
  message: `provenance.model().is_some()` && `project_cwd().is_some()` &&
  `account().is_none()`. A Desktop message: `account().is_some()` &&
  `model().is_none()` && `project_cwd().is_none()`.
- **B-9 — dedup / monotonic / newer-wins.** Re-merge the same batch → `len()`
  unchanged (idempotent). Merge a later batch that **omits** one key and carries a
  **newer-`updated`** version of another → the omitted key is **retained**
  (monotonic) and the newer version **won**.
- **B-10 — non-lossy.** Every message in the corpus has a `raw_ref` (correct
  `Source` + non-empty `locator`); every extracted entity (`Project`, `Memory`,
  `SessionMeta`) has a `raw_ref`.
- **B-11 — full taxonomy + kinds + entities + exclusions.** Among the Code
  messages, all three `MessageKind`s appear (Authored, Context, Event); the
  post-compaction message threads across the boundary (its `parent_id` is the
  pre-compaction tail, not the boundary); the three entities extracted; and an
  **excluded** sidecar (`last-prompt` / transient) is **absent** from the
  `SessionMeta` fold (present in the raw pairs, not in the entity).

## Gates + reporting

- `cargo test --workspace` (the new test green), `cargo clippy --all-targets -D
  warnings` (pedantic), `cargo fmt --check`, `cargo doc` — all exit 0 on a ≥1.88
  toolchain. No `unsafe`. Synthetic fixtures only.
- Report: the test name(s) + that all five assertions pass, as the evidence for
  B-7…B-11. **You don't close the arc** — that's CDC's arc `closing-report.md` +
  an independent gate. Flag any place a property was awkward to demonstrate (it
  may reveal a real seam).

## Out of scope

No persistence, no new library code beyond what the demo needs (if a small public
accessor is genuinely missing, add it minimally and flag it). This is a
demonstration of what already exists, composed.
