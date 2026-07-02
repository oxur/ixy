# arc02 · slice04 — Desktop normalizer (slice doc)

## Goal

The symmetric partner to slice02: a normalizer mapping a Claude Desktop export
conversation/message → `NormalizedMessage` (kinded), reusing the shared
`NormalizeError` and the slice01 types. Targets the kinded model from slice03, and
carries the **session-assembly seam** the slice03 finding surfaced (assemble the
conversation, then resolve tree threading).

Designed against `../../arc01-discovery/corpus-map.md` §2b + the slice02 Desktop
findings (`workbench/2026.06.30-discovery-desktop-export.md`) and slice03's
handoff notes. **rust-guidelines** governs. CC implements; CDC verifies.

## Scope

**In:**

- **Deserialize** the Desktop export (serde), open-union posture: conversation
  `{uuid, name, summary, account{uuid}, created_at, updated_at, chat_messages[]}`;
  message `{uuid, parent_message_uuid, sender, text, content[], attachments[],
  files[], created_at, updated_at}`.
- **Map per message:** `sender`→`Role` (human→Human, assistant→Assistant);
  `content[]`→`Block` (reuse the Code block mapping — text/thinking/tool_use/
  tool_result; else `Meta`); `attachments[]`/`files[]` → `Meta` blocks *within the
  authored turn* (they're per-message fields, not separate records — confirm
  in-trust-domain); provenance (`account.uuid`→account, `conversation.uuid`→
  session anchor; **no** model/cwd/version); timestamps (`created_at`→`created`,
  `updated_at`→`updated` via `with_updated`, jiff-parsed, fallible); `raw_ref`
  (`Source::Desktop`, `conversations.json#<conv-uuid>/<msg-uuid>`).
- **Kinding:** Desktop turns are `Authored` (human/assistant). Desktop has **no
  `system`** → no `Event`; attachments are per-message blocks, not separate
  `Context` records → expected **all Authored** (confirm the attachment shape).
- **Threading (session-assembly):** detect the **sentinel root** (Desktop roots use
  a sentinel parent, not null — confirm the sentinel value in-trust-domain) →
  `Thread::root`; else `Thread::child(parent_message_uuid)`. **Keep all branches**
  (edits/regenerations fork the tree) as messages, tagging forks with `BranchId`.

**Out:** dedup/merge (slice05); Projects/Memories (slice06); the arc03 embed
filter; **canonical-path *selection*** (see decision below) — this slice keeps the
whole tree; picking the "current" version is downstream.

## Decision — canonical reading path (recommend + confirm)

Desktop trees have 53 branch points. **Recommendation: keep *all* branch messages
at normalize time (non-lossy); defer canonical-path selection (latest-leaf) to
arc03/query.** This is consistent with the crate's spine (raw_ref, Event-keep,
monotonic merge) and with the Event decision — *marking/keeping* is normalize's
job, *filtering/selecting* is the consumer's. Dropping superseded branches at
ingest would be the one lossy step. **Confirm** (or override to
latest-leaf-at-normalize, which I'd advise against). Either way slice04 keeps all
branches — the decision only affects whether a *later* stage prunes.

## Test-data rule

Synthetic/redacted fixtures only. CC verifies the sentinel value, `sender` set,
and attachment shape in-trust-domain (against the mounted export), commits only
synthetic fixtures.

## Verification approach

CC implements + self-closes (`attested`); CDC reproduces structure/logic by
reading + reasons over synthetic tests; operator/CI runs the cargo gates →
`reproduced`.

## Exit criteria

All ledger rows final; a synthetic Desktop conversation normalizes to
`NormalizedMessage`s (Authored; account provenance; created/updated; raw_ref);
sentinel roots detected; branch trees kept with `BranchId`; `cargo test`/`clippy
-D warnings`/`fmt` clean. Symmetric with slice02 — both sources now feed one model.
