# CC assignment — arc02 · slice02: Code normalizer

You are **CC** (implementer). Load the **collaboration-framework** and
**rust-guidelines** (`11-anti-patterns.md` first, then `01`, `03-error-handling.md`,
`05-type-design.md`; skim `15-cargo/` for the workspace dep). Ledger discipline;
CDC + operator/CI verify.

## The job (two steps, in order)

**Step 1 — time-model revision (arc-plan v1.3 decision).**
- Add **`jiff`** to `[workspace.dependencies]` and depend on it in `ixy-core`.
- Replace `NormalizedMessage.timestamp` with two **flat** fields:
  `created: jiff::Timestamp` and `updated: jiff::Timestamp`. **Remove** the crate's
  string `Timestamp` newtype (it only backed the message time) and its re-export;
  update slice01's tests/doctests to the new shape. `cargo build`/`test` stay green.

**Step 2 — the Code normalizer** (`ixy-core`): a pure function
`raw Code JSONL record → NormalizedMessage`.
- **Deserialize** with serde/serde_json in an **open-union** posture — tolerate
  unknown and absent fields (10+ CLI versions drift; corpus-map §2a). Do not reject
  a record because a field moved or is new.
- **Disposition all 13 record types** (corpus-map §2a): the 4 envelope types
  (`assistant`/`user`/`attachment`/`system`) → `NormalizedMessage`; the 9 sidecars
  (`ai-title`, `last-prompt`, `permission-mode`, `mode`, `file-history-snapshot`,
  `agent-name`, `queue-operation`, `pr-link`, `custom-title`) → metadata-or-skip,
  each **named** — no type silently unhandled (make the match exhaustive).
- **Map:** `type`/`message.role` → `Role`; `message.content[]` → `Block`
  (text/thinking/tool_use/tool_result; anything else → `Meta{kind,data}`);
  provenance (`cwd`→`project_cwd`, `message.model`→`model`, `sessionId`, config-root;
  leave `account` `None`); threading (`uuid`/`parentUuid`; `parentUuid==null` →
  `Thread::root`; bridge `logicalParentUuid` across compaction boundaries);
  timestamps (record `timestamp` → `created`, `updated = created`; parse via `jiff`,
  **fallible** → a `thiserror` variant); `raw_ref` (`Source::Code`, a locator) on
  every message.

## Test-data rule — non-negotiable (privacy)

**Only synthetic / redacted fixtures in the repo.** Never commit real conversation
content — `users`/tool output can carry PII/secrets (the hygiene wall). You may read
the real corpus in your trust domain to *shape* realistic fixtures, but commit only
synthetic ones (in-crate `#[cfg(test)]` or a gitignored fixtures path).

## rust-guidelines

Errors via `thiserror` (`#[from]` serde_json + jiff parse errors; a variant for an
unhandled/invalid record); `?` not `unwrap` off invariant paths; no `unsafe`
(workspace forbids it); `#[non_exhaustive]` already on the enums; keep `clippy
--all-targets -D warnings` (pedantic) + `fmt` clean.

## Reporting (ledger discipline)

1. Fill Evidence at `attested` per row (commit + Verify output).
2. **Per-row walk** in `closing-report.md`; no prose summaries.
3. **Bubble-up to arc02** (Part IV): did slice02 deliver the Code side; what did
   real records reveal the plan/types didn't anticipate (a block kind, a role, a
   provenance field, a threading edge like orphaned `parentUuid`?); the silent-drop
   diff. Flag anything slice03 (Desktop) should know.
4. Name uncertainty; no silent drops — all 10 rows dispositioned.

## Out of scope

Desktop normalizer (slice03), dedup/merge (slice04), Projects/Memories (slice05),
persistence (arc04). Build the Code→record mapping, not the storage or the merge.
