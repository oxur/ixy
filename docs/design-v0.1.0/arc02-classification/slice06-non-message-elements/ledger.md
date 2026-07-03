# arc02 · Slice 06: non-message elements

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only. **Gated on operator
confirming the disposition table (slice-doc).**_

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| PM-1 | Disposition table confirmed + recorded (each element: include-as-entity / exclude-with-rationale) | closing report reflects the confirmed table | serious | slice-doc | open | | operator-confirmed |
| PM-2 | `Project` entity + extractor (Desktop `projects/*.json`): uuid, name, description, prompt_template, docs[]; `raw_ref` | `cargo test pm_project_*` | serious | slice-doc | open | | high-signal context |
| PM-3 | `Memory` entity + extractor (Desktop `memories.json`): account, conversations_memory, project_memories; `raw_ref` | `cargo test pm_memory_*` | serious | slice-doc | open | | distilled account memory |
| PM-4 | `SessionMeta` (Code): fold kept `CodeSidecar`s (Title, PrLink, AgentName) keyed by `sessionId`; `raw_ref` | `cargo test pm_session_meta_*` | serious | slice-doc | open | | from slice02's sidecars |
| PM-5 | Excluded elements documented + rationale (LastPrompt, TransientState, history.jsonl, sessions/*.json); note they remain in bedrock (non-lossy) | closing report §Exclusions | correctness | slice-doc | open | | exclude ≠ delete |
| PM-6 | Every kept entity carries `raw_ref` (`Source`, locator) + provenance | `cargo test pm_raw_ref_*` | serious | slice-doc | open | | non-lossy for entities |
| PM-7 | Deserialize tolerant (open-union); synthetic fixtures only | `cargo test pm_deser_*`; inspect fixtures | serious | slice-doc | open | | reuse the posture |
| PM-8 | `clippy -D warnings` + `fmt` + `doc` clean; no `unsafe`; MSRV (task #16) landed so gates run on declared toolchain | run gates; check `rust-version` | serious | slice-doc | open | | quality floor + arc-close prep |

## What Worked

_(At slice close.)_

## Closure

Closed at commit <pending> on <date>. Verified by: CDC + operator/CI cargo run.
Rows: 8. Done: <n>. Deferred: <n>. No-op: <n>.
Evidence strength: `attested` (CC) → `reproduced` (CDC structure/logic + operator cargo gates).
