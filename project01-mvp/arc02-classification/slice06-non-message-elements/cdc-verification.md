# arc02 · slice06 — non-message elements — CDC verification

**Seat:** CDC (independent verifier). **Date:** 2026-07-03. **Verifies:** CC's
closing ledger (PM-1…PM-8, all `attested`) against the actual source
(`entities.rs`, `Cargo.toml`). **Verdict:** **reproduced by reading; correct.**
Cargo exit-code rows attested (on ≥1.88), pending operator run. No defects. arc02's
final slice.

## Per-row verdict

| Row | CDC | Note |
|-----|-----|------|
| PM-1 disposition confirmed | **reproduced** | operator confirmed as-recommended (AskUserQuestion); module docs record the table + exclusions. |
| PM-2 Project | **reproduced** | `Project`+`ProjectDoc` (`ProjectId`/`DocId` newtypes); `extract_project`; docs mapped; `raw_ref` `projects/<uuid>.json`. |
| PM-3 Memory | **reproduced** | `extract_memory` → `Vec<Memory>` (array); `conversations_memory` string, `project_memories` **`serde_json::Value`** (the object CC caught); `raw_ref` `memories.json#<account>`. |
| PM-4 SessionMeta | **reproduced** | `extract_session_meta` folds `(SessionId, CodeSidecar)` via `BTreeMap` (sorted, deterministic); Title last-wins, PrLink/AgentName appended; excluded sidecars → `_ => {}`. |
| PM-5 exclusions | **reproduced** | module docs + closing report document the 4 excluded elements + exclude-≠-delete (bedrock-retained). |
| PM-6 raw_ref | **reproduced** | every entity carries a `Source`+locator `raw_ref` (Project/Memory Desktop, SessionMeta Code). |
| PM-7 tolerant deser | **reproduced** | all-`Option` raw structs + serde ignores unknowns; missing required uuid → `MissingField`. Synthetic fixtures. |
| PM-8 floor + MSRV | **reproduced (MSRV/redaction)** / cargo attested | `rust-version = "1.88"` in the manifest (task #16 landed); entity `Debug` redacts prompt/doc/memory bodies (evidence-backed by real PII found in-trust-domain); `unsafe`-forbid holds; clippy/fmt/doc exit-0 attested (on 1.90 + 1.93). |

Redaction extended to entities uniformly (Project/ProjectDoc/Memory redact bodies;
SessionMeta derives `Debug` — correct, its fields are labels/provenance, not secret).
The `#[allow(clippy::struct_field_names)]` on `Memory` is documented (schema fidelity)
— acceptable.

## Caveat dispositions

- **MSRV verified on 1.90, not exactly 1.88.** Acceptable: the only >1.85 feature is
  the let-chain (1.88), and 1.90 is a 1.88+ toolchain, so "builds on ≥1.88" is
  reproduced. A **1.88-pinned CI job** would upgrade it from strongly-attested to
  exactly-reproduced — recommend adding it with the CI (part of task #16's verify step).
- **`SessionMeta.title` last-wins** (`ai-title` vs `custom-title`) — can't prefer a
  user's custom title. Low stakes; acceptable. If it ever matters, prefer `custom-title`.
- **No entity cross-ingest merge** — out of scope; mirror slice05's rule if/when
  entities are re-ingested. Tracked.

## Gate

**slice06 proposed-closed.** Structure/logic reproduced; cargo exit-code rows fold
into the **arc-close full-workspace run** (which also reproduces B-4/B-5/B-6). **arc02
is 6/6 on slice work → the arc close runs next** (composition demo B-7…B-11 +
independent gate). No defects.
