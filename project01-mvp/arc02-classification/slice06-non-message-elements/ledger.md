# arc02 · Slice 06: non-message elements

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only. **Gated on operator
confirming the disposition table (slice-doc).**_

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| PM-1 | Disposition table confirmed + recorded (each element: include-as-entity / exclude-with-rationale) | closing report reflects the confirmed table | serious | slice-doc | done | attested: **operator confirmed "as recommended"** this session (AskUserQuestion, PM-1 gate). Table + exclusion rationales recorded in closing report §Disposition / §Exclusions. | operator-confirmed |
| PM-2 | `Project` entity + extractor (Desktop `projects/*.json`): uuid, name, description, prompt_template, docs[]; `raw_ref` | `cargo test pm_project_*` | serious | slice-doc | done | attested: `pm_project_extract` — `Project{id,name,description,prompt_template,docs:Vec<ProjectDoc{id,filename,content,created_at}>,raw_ref}`; shapes confirmed in-trust-domain. | high-signal context |
| PM-3 | `Memory` entity + extractor (Desktop `memories.json`): account, conversations_memory, project_memories; `raw_ref` | `cargo test pm_memory_*` | serious | slice-doc | done | attested: `pm_memory_extract` — `memories.json` is an array → `Vec<Memory>`; `account_uuid`→account, `conversations_memory`(string), `project_memories`(**object** → `serde_json::Value`). | distilled account memory |
| PM-4 | `SessionMeta` (Code): fold kept `CodeSidecar`s (Title, PrLink, AgentName) keyed by `sessionId`; `raw_ref` | `cargo test pm_session_meta_*` | serious | slice-doc | done | attested: `pm_session_meta_fold` — `extract_session_meta` folds `(SessionId, CodeSidecar)` pairs by session (Title→title last-wins, PrLink/AgentName→appended; excluded sidecars ignored); sorted by session id. | from slice02's sidecars |
| PM-5 | Excluded elements documented + rationale (LastPrompt, TransientState, history.jsonl, sessions/*.json); note they remain in bedrock (non-lossy) | closing report §Exclusions | correctness | slice-doc | done | attested: closing report §Exclusions documents each of the four excluded elements with rationale + the exclude-≠-delete (bedrock-retained) note. | exclude ≠ delete |
| PM-6 | Every kept entity carries `raw_ref` (`Source`, locator) + provenance | `cargo test pm_raw_ref_*` | serious | slice-doc | done | attested: `pm_raw_ref_on_entities` — Project `Desktop/projects/<uuid>.json`, Memory `Desktop/memories.json#<account>`, SessionMeta `Code/session:<id>`. | non-lossy for entities |
| PM-7 | Deserialize tolerant (open-union); synthetic fixtures only | `cargo test pm_deser_*`; inspect fixtures | serious | slice-doc | done | attested: `pm_deser_tolerant` — unknown fields ignored, absent optionals defaulted, missing required uuid → `MissingField`. All fixtures synthetic inline JSON (no real content). | reuse the posture |
| PM-8 | `clippy -D warnings` + `fmt` + `doc` clean; no `unsafe`; MSRV (task #16) landed so gates run on declared toolchain | run gates; check `rust-version` | serious | slice-doc | done | attested: `clippy --all-targets -- -D warnings` (pedantic) 0, `fmt` 0, `doc` 0, 0 `unsafe`. **Task #16 landed**: `rust-version = "1.88"` (edition stays 2024). **Verified: build+test clean on Rust 1.90** (nearest installed ≥ MSRV; 1.88 not installed — see caveat). | quality floor + arc-close prep |

## What Worked

- **Honored the PM-1 gate before writing code** — asked the operator to confirm
  the disposition table (they confirmed as-recommended), rather than assuming.
- **Verify-first grounded the extractors** — confirmed `Project`/`Memory` shapes
  in-trust-domain, which caught `project_memories` being an **object** (→
  `serde_json::Value`, not a string) and `conversations_memory` holding **real
  PII** (→ the redaction decision is evidence-backed, not speculative).
- **Redacting `Debug` extended to entities** — Project prompt/doc bodies and
  Memory blobs never print in `{:?}` (`pm_debug_redacts`), keeping the crate's
  secret posture uniform across messages *and* entities.
- **Landed the MSRV fix (task #16) here** and verified on **1.90** (nearest
  installed ≥ 1.88), not just asserted — closes the arc-close toolchain blocker.
- **`(SessionId, CodeSidecar)` pairs** let `SessionMeta` reuse slice02's sidecar
  model while supplying the `sessionId` that `CodeSidecar` dropped — no slice02
  change needed.

## Closure

Closed at commit <pending operator gate> on 2026-07-03. Verified by: CDC + operator/CI (pending).
Rows: 8. Done: 8. Deferred: 0. No-op: 0.
Evidence strength: all rows `attested` (CC) — awaiting CDC (structure/logic) +
operator/CI cargo gates (`build`/`test` 42 unit + 2 doctest/`clippy -D warnings`
pedantic/`fmt`/`doc`, all exit 0 locally on 1.93 **and 1.90**) → `reproduced`.
Caveat: exact-1.88 toolchain not installed; MSRV compliance verified on 1.90
(nearest ≥ 1.88) + by declaration (only >1.85 feature used is let-chains, 1.88).
