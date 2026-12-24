# CC assignment — arc02 · slice04: Desktop normalizer

You are **CC** (implementer). Load the **collaboration-framework** and
**rust-guidelines** (`11-anti-patterns.md`, `03-error-handling.md`,
`05-type-design.md`). Ledger discipline; CDC + operator/CI verify. Spec:
`slice-doc.md`; rows: `ledger.md` (DT-1…DT-8).

## The job

The symmetric partner to slice02 — normalize a **Claude Desktop export**
conversation/message → `NormalizedMessage`, reusing `NormalizeError`, the slice01
types, the slice03 `MessageKind`, and (where shapes match) the Code block-mapping
helpers. New module (e.g. `desktop.rs`).

- **Deserialize** (serde, open-union): conversation `{uuid, name, summary,
  account{uuid}, created_at, updated_at, chat_messages[]}`; message `{uuid,
  parent_message_uuid, sender, text, content[], attachments[], files[],
  created_at, updated_at}`. Field shapes per `corpus-map.md` §2b +
  `workbench/2026.06.30-discovery-desktop-export.md`.
- **Map:** `sender`→`Role` (human→Human, assistant→Assistant); `content[]`→`Block`
  (reuse the Code block mapping — text/thinking/tool_use/tool_result; else `Meta`);
  `attachments[]`/`files[]`→`Meta` blocks *within the authored turn*; provenance
  (`account.uuid`→account, `conversation.uuid`→session anchor; model/cwd/version
  `None`); `created_at`→`created`, `updated_at`→`updated` (`with_updated`, jiff,
  fallible); `raw_ref`(`Source::Desktop`, `conversations.json#<conv>/<msg>`).
- **Kinding:** authored turns → `Authored` (Desktop has no `system` → no `Event`;
  attachments are per-message fields, not separate records → expect **all
  Authored**, no `Context` records — confirm the shape in-trust-domain).
- **Threading (session-assembly):** detect the **sentinel root** → `Thread::root`;
  else `Thread::child`. **Keep all branch messages** (edits/regenerations fork the
  tree), tagging forks with `BranchId`. Do **not** drop superseded branches —
  canonical-path selection is deferred to arc03 (see the slice-doc decision).

## Verify-first, in-trust-domain (like slice02/03)

Before coding, confirm against the mounted export: **the sentinel-root value**
(what a Desktop root's `parent_message_uuid` actually holds — slice02 found 0 null
parents), the **`sender`** value set, and whether **attachments/files** are
per-message fields (expected) vs separate records. Ground the mapping, then
implement. **Commit only synthetic fixtures — no real conversation content.**

## rust-guidelines / privacy

Reuse `NormalizeError` (`#[from]` serde_json + jiff); `?` not `unwrap`; no
`unsafe`; `#[non_exhaustive]` already on the enums; `clippy --all-targets -D
warnings` (pedantic) + `fmt` clean. Synthetic fixtures only.

## Reporting (ledger discipline)

1. Evidence at `attested` per row (commit + Verify output).
2. **Per-row walk** in `closing-report.md`; no prose summaries.
3. **Bubble-up to arc02** (Part IV): did slice04 deliver the Desktop side; what the
   real Desktop data revealed (the sentinel value, branch-tree shape, any block
   kind or field the plan/types didn't anticipate); the session-assembly shape for
   trees vs Code's compaction pre-pass; anything slice05 (dedup/merge) should know
   (both sources now produce `NormalizedMessage`s — merge keys on `updated`); the
   silent-drop diff.
4. Name uncertainty; no silent drops — all 8 rows dispositioned.

## Out of scope

Dedup/merge (slice05), Projects/Memories (slice06), the arc03 embed filter,
canonical-path *selection* (keep all branches; arc03 picks). Persistence is arc04.
