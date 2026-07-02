# arc02 · Slice 02: Code normalizer

## Ledger

_CC (implementer) fills Status + Evidence (`attested`); CDC reproduces what the
sandbox allows + operator/CI runs cargo gates → `reproduced`. Tests use
**synthetic** fixtures only (privacy)._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| C-1 | Time model revised: `jiff` added; `NormalizedMessage` has flat `created`/`updated: jiff::Timestamp`; string `Timestamp` newtype removed | `cargo build`; grep the fields + absence of string `Timestamp` | serious | arc-plan v1.3 | done | attested: `jiff` in `[workspace.dependencies]` + `ixy-core`; `message.rs` has `created: Timestamp` / `updated: Timestamp` (jiff); `new()` sets `updated=created`, `with_updated()` added; string `Timestamp` gone from `ids.rs` + re-export. `cargo build` exit 0. | opening step |
| C-2 | Code envelope types deserialize from JSONL (serde), tolerant to version drift / unknown fields | `cargo test code_deser_*` on synthetic records incl. unknown fields | serious | slice-doc | done | attested: `code_deser_tolerates_unknown_and_absent_fields` passes — record with unknown top-level + `message` fields and absent `cwd`/`model` normalizes. serde ignores unknowns; `Option` fields tolerate absence. | open-union posture |
| C-3 | Role mapping: Code `type`/`message.role` → `Role` for all message-bearing types | `cargo test code_role_*` | correctness | slice-doc | done | attested: `code_role_maps_type_and_role` — user→Human, assistant→Assistant, system→System, attachment→System. `message.role` preferred, falls back to `type`. | |
| C-4 | Block mapping: `message.content[]` → `Block` (text/thinking/tool_use/tool_result; unknown → `Meta`) | `cargo test code_blocks_*` | serious | slice-doc | done | attested: `code_blocks_maps_content_types` (5 kinds incl. unknown→Meta) + `code_blocks_string_content_is_single_text`. **Field names verified against real corpus** (`text.text`, `thinking.thinking`, `tool_use.name/input`, `tool_result.content`) — no real content committed. | |
| C-5 | Provenance mapping: `cwd`→project_cwd, `message.model`→model, `sessionId`, config-root; `account` left `None` | `cargo test code_provenance_*` | serious | slice-doc | done | attested: `code_provenance_maps_fields` — cwd→project_cwd, model→model, sessionId→anchor, config_root+machine from context; `account` None. | Code side of sparse union |
| C-6 | Threading: `uuid`/`parentUuid`→`Thread`; `parentUuid==null`→root; `logicalParentUuid` compaction bridge handled | `cargo test code_thread_*` | serious | slice-doc | done | attested: `code_thread_root_child_and_compaction_bridge` — null→root, parent→child, and `parentUuid==null` + `logicalParentUuid` present → bridged child (not root) via `parent_uuid.or(logical_parent_uuid)`. | |
| C-7 | Timestamp parsing: record `timestamp`→`created`; `updated=created`; parse failure → error variant | `cargo test code_timestamp_*` (incl. a bad-timestamp case) | serious | arc-plan v1.3 | done | attested: `code_timestamp_parses_and_errors` — good→created==updated==parsed; bad→`NormalizeError::Timestamp`; missing→`MissingField{timestamp}`. `jiff` parse, `#[from] jiff::Error`. | fallible (thiserror) |
| C-8 | **All 13 record types dispositioned** — envelope→message, each sidecar→metadata/skip, none silently unhandled | `cargo test code_disposition_*`; match is exhaustive over the 13 | serious | slice-doc | done | attested: `code_disposition_all_13_types` exercises all 13 + an unknown type. `match` over `RecordType` is exhaustive (no `_`); `#[serde(other)]`→`Unknown`→`UnknownType`. 4 envelope→Message, 9 sidecar→named `CodeSidecar`. | no silent drop |
| C-9 | `raw_ref` (`Source::Code`, locator) set on every produced message | `cargo test code_raw_ref_*` | serious | slice-doc | done | attested: `code_raw_ref_on_every_message` — every message has `RawRef{Source::Code, "<source_file>#<uuid>"}`; built unconditionally in `envelope_to_message`. | non-lossy |
| C-10 | Tests on **synthetic** fixtures only (no real corpus content committed); `clippy -D warnings` + `fmt` clean; no `unsafe` | inspect fixtures; run clippy/fmt; `grep unsafe`=none | serious | slice-doc | done | attested: all fixtures are synthetic inline JSONL literals (fake ids/paths/content); `clippy --all-targets -- -D warnings` (pedantic) exit 0; `fmt --check` exit 0; `cargo doc` exit 0; 0 lines of `unsafe`. | privacy + quality floor |

## What Worked

- **Grounded the block mapping in the real corpus before closing.** The inner
  block field names (`thinking.thinking`, `tool_use.name/input`,
  `tool_result.content`) were inferred, then *verified* against the real Code
  JSONL in-trust-domain (no content committed). Turned an assumption into a
  checked fact — and confirmed `tool_result` lives in *user* turns.
- **Exhaustive `match` over a `#[serde(other)]` enum** gives C-8 for free:
  unknown types deserialize to `Unknown` (drift-tolerant) *and* the compiler
  forbids a silently-unhandled type (a new `RecordType` variant fails to compile).
- **Open-union via serde defaults** — `Option` fields + ignored unknowns — needed
  no custom deserializer; the tolerance is structural, not hand-rolled.
- **`updated = created` as a constructor default** kept `new()` at 7 args (no
  `too_many_arguments`) *and* modeled the Code reality (unedited) exactly, with
  `with_updated()` waiting for slice03's Desktop `updated_at`.
- **Clippy pedantic clean on the first run again** — inlined format args,
  `#[from]` conversions, `# Errors` docs written up front.

## Closure

**Closed 2026-07-01.** Verified by: CDC (`cdc-verification.md`, structure/logic reproduced)
+ operator cargo run (build ✓, test ✓ 17 unit + 2 doctest, clippy pedantic -D warnings ✓,
fmt --check ✓).
Rows: 10. Done: 10. Deferred: 0. No-op: 0.
Evidence strength: **all 10 rows reproduced** (CDC structure/logic + operator cargo gates).
**slice02 CLOSED; B-2 → done.**
