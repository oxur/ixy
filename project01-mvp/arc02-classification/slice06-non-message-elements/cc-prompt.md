# CC assignment — arc02 · slice06: non-message elements

You are **CC** (implementer). Load the **collaboration-framework** and
**rust-guidelines** (`11-anti-patterns.md`, `05-type-design.md`,
`03-error-handling.md`). Ledger discipline; CDC + operator/CI verify. Spec:
`slice-doc.md`; rows: `ledger.md` (PM-1…PM-8).

## Gate before starting

**Do not start until the operator has confirmed the disposition table** in the
slice-doc (which elements become entities, which are excluded). The table is a
recommendation; the operator's confirmation is PM-1. If they adjust it, implement
the adjusted table.

## The job

Model and extract the **non-message** corpus entities (new types in `ixy-core`, not
`NormalizedMessage`):

- **`Project`** (from Desktop `projects/*.json`): `{ uuid, name, description,
  prompt_template, docs: Vec<ProjectDoc { uuid, filename, content, created_at }>,
  raw_ref }`.
- **`Memory`** (from Desktop `memories.json`): `{ account, conversations_memory,
  project_memories, raw_ref }`.
- **`SessionMeta`** (from Code): fold the *kept* `CodeSidecar`s (Title, PrLink,
  AgentName) keyed by `sessionId` → `{ session_id, title?, pr_links, agent_names,
  raw_ref }`.

Extractors take the raw JSON (open-union serde, tolerant) → the entity. Every kept
entity carries a `raw_ref` (`Source`, locator) — non-lossy, same as messages.

## Exclusions (record, don't build)

`last-prompt`, the TransientState sidecars (`mode`/`permission-mode`/
`queue-operation`/`file-history-snapshot`), `history.jsonl`, and `sessions/*.json`
are **excluded** (per the confirmed table) — they stay in the raw bedrock but are
not modeled as entities. Document each with its rationale in the closing report;
**exclude ≠ delete** (bedrock retains everything via `raw_ref`-able archives).

## rust-guidelines / privacy / MSRV

`thiserror` for fallible extraction; no `unsafe`; `#[non_exhaustive]` on public
enums; `clippy --all-targets -D warnings` (pedantic) + `fmt` clean. **Synthetic
fixtures only.** If task #16 (MSRV → `rust-version = "1.88"`, edition stays 2024)
hasn't landed, land it with this slice so the gates + arc-close demo run on the
declared toolchain.

## Reporting (ledger discipline)

1. Evidence at `attested` per row (commit + Verify output).
2. **Per-row walk** in `closing-report.md`; the confirmed disposition table + the
   exclusion rationales; no prose summaries.
3. **Bubble-up to arc02** (Part IV): did slice06 deliver the entity model; anything
   the arc close (composition rows B-7…B-11) or arc03/arc04 should know (entities sit
   alongside messages; arc04 persists, arc03 embeds); the silent-drop diff. **This is
   arc02's last slice** — note what the composition demo should exercise.
4. Name uncertainty; no silent drops — all 8 rows dispositioned.

## Out of scope

Persistence (arc04), embedding (arc03), cross-ingest merge of entities (mirror
slice05's rule later if needed). Build the entity types + extractors, not the store.
