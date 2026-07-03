# arc02 · slice06 — non-message elements (slice doc)

## Goal

The last classification slice: decide, for each **non-message** element in the
corpus, whether it becomes a first-class **entity** or is **excluded with
rationale**, and implement the kept ones. This closes the "what is the corpus made
of" question — messages (slices 02–05) *plus* the surrounding context.

Designed against `../../arc01-discovery/corpus-map.md` §6–7 (Projects, Memory) +
slice02's `CodeSidecar`. **rust-guidelines** governs. CC implements; CDC verifies.

## Disposition table (RECOMMENDED — confirm before CC implements)

Every "exclude" is **non-lossy**: excluded elements remain in the raw bedrock
(archives / JSONL); they simply don't become first-class queryable entities.

| Element | Source | Recommended | Rationale |
|---------|--------|-------------|-----------|
| **Projects** (`prompt_template` + `docs[]`) | Desktop | **INCLUDE** — `Project` entity | High-signal: project intent (the prompt template) + attached reference docs; embeddable/retrievable context. |
| **Memory** (`memories.json`) | Desktop | **INCLUDE** — `Memory` entity (per account) | Distilled account memory — exactly what a memory tool wants to keep. |
| **Titles** (`ai-title`, `custom-title`) | Code | **INCLUDE** — `SessionMeta` (session name) | Searchable session labels; cheap, useful. |
| **PR links** (`pr-link`) | Code | **INCLUDE** — `SessionMeta` (PR provenance) | Ties a session to a PR — useful provenance. |
| **Agent names** (`agent-name`) | Code | **INCLUDE (light)** — `SessionMeta` | Sub-agent attribution; low cost. |
| **LastPrompt** (`last-prompt`) | Code | **EXCLUDE** | Resume marker; redundant with the session's own prompts. |
| **TransientState** (`mode`, `permission-mode`, `queue-operation`, `file-history-snapshot`) | Code | **EXCLUDE** | UI/transient state; no retrieval value. |
| **`history.jsonl`** (global prompt timeline) | Code | **EXCLUDE/DEFER** | Redundant — the prompts already live in the session messages; a thin index, not new content. |
| **`sessions/*.json`** (REPL/env state) | Code | **EXCLUDE** | Not transcripts. |

## Scope

**In:**

- Confirm the disposition table (operator).
- Implement the **kept** entities in `ixy-core` (new types, not `NormalizedMessage`):
  - `Project { uuid, name, description, prompt_template, docs: Vec<ProjectDoc{uuid, filename, content, created_at}>, raw_ref }`
  - `Memory { account, conversations_memory, project_memories, raw_ref }`
  - `SessionMeta { session_id, title?, pr_links, agent_names, raw_ref }` (folded from
    the kept `CodeSidecar`s, keyed by `sessionId`)
- Extractors: Desktop `projects/*.json` → `Project`; `memories.json` → `Memory`;
  Code `CodeSidecar` stream → `SessionMeta`.
- Every kept entity carries a `raw_ref` (non-lossy) + its provenance (`Source`,
  locator).
- Record the excluded elements + rationale (they stay in bedrock).

**Out:** persistence / how entities sit alongside messages (arc04); embedding
(arc03); the merge of entities across ingests (mirror slice05's rule later if needed).

## Test-data rule

Synthetic fixtures only — small hand-built project/memory/sidecar JSON.

## Verification approach

CC implements + self-closes (`attested`); CDC reproduces structure/logic by reading
+ reasons over synthetic tests; operator/CI runs the cargo gates → `reproduced`.
**MSRV:** land task #16 (`rust-version = "1.88"`, edition stays 2024) with or before
this slice so the arc-close demo runs on the declared toolchain.

## Exit criteria

Disposition table confirmed; kept entities implemented + extracted with `raw_ref`;
excluded elements documented with rationale; `cargo test`/`clippy -D warnings`/`fmt`
clean. This is arc02's final slice — the arc close (composition + gate) runs next.
