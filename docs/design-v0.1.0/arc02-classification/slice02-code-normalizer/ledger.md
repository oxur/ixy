# arc02 · Slice 02: Code normalizer

## Ledger

_CC (implementer) fills Status + Evidence (`attested`); CDC reproduces what the
sandbox allows + operator/CI runs cargo gates → `reproduced`. Tests use
**synthetic** fixtures only (privacy)._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| C-1 | Time model revised: `jiff` added; `NormalizedMessage` has flat `created`/`updated: jiff::Timestamp`; string `Timestamp` newtype removed | `cargo build`; grep the fields + absence of string `Timestamp` | serious | arc-plan v1.3 | open | | opening step |
| C-2 | Code envelope types deserialize from JSONL (serde), tolerant to version drift / unknown fields | `cargo test code_deser_*` on synthetic records incl. unknown fields | serious | slice-doc | open | | open-union posture |
| C-3 | Role mapping: Code `type`/`message.role` → `Role` for all message-bearing types | `cargo test code_role_*` | correctness | slice-doc | open | | |
| C-4 | Block mapping: `message.content[]` → `Block` (text/thinking/tool_use/tool_result; unknown → `Meta`) | `cargo test code_blocks_*` | serious | slice-doc | open | | |
| C-5 | Provenance mapping: `cwd`→project_cwd, `message.model`→model, `sessionId`, config-root; `account` left `None` | `cargo test code_provenance_*` | serious | slice-doc | open | | Code side of sparse union |
| C-6 | Threading: `uuid`/`parentUuid`→`Thread`; `parentUuid==null`→root; `logicalParentUuid` compaction bridge handled | `cargo test code_thread_*` | serious | slice-doc | open | | |
| C-7 | Timestamp parsing: record `timestamp`→`created`; `updated=created`; parse failure → error variant | `cargo test code_timestamp_*` (incl. a bad-timestamp case) | serious | arc-plan v1.3 | open | | fallible (thiserror) |
| C-8 | **All 13 record types dispositioned** — envelope→message, each sidecar→metadata/skip, none silently unhandled | `cargo test code_disposition_*`; match is exhaustive over the 13 | serious | slice-doc | open | | no silent drop |
| C-9 | `raw_ref` (`Source::Code`, locator) set on every produced message | `cargo test code_raw_ref_*` | serious | slice-doc | open | | non-lossy |
| C-10 | Tests on **synthetic** fixtures only (no real corpus content committed); `clippy -D warnings` + `fmt` clean; no `unsafe` | inspect fixtures; run clippy/fmt; `grep unsafe`=none | serious | slice-doc | open | | privacy + quality floor |

## What Worked

_(At slice close.)_

## Closure

Closed at commit <pending> on <date>. Verified by: CDC + operator/CI cargo run.
Rows: 10. Done: <n>. Deferred: <n>. No-op: <n>.
Evidence strength: `attested` (CC) → `reproduced` (CDC structure/logic + operator cargo gates).
