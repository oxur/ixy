# arc02 · slice04 — Desktop normalizer — CC closing report

**Seat:** CC (implementer). **Date:** 2026-07-02.
**Crate:** `crates/ixy-core` (new `desktop.rs`; shared `content.rs` extracted from
`code.rs`).
**Ledger:** 8 rows (DT-1…DT-8). **Done: 8 · Deferred: 0 · No-op: 0.**
All evidence `attested` by CC; awaiting CDC + operator/CI `reproduced`.

Gate summary (real exit codes): build 0 · test 0 (**30 unit + 2 doctest**) ·
clippy `--all-targets -- -D warnings` 0 (pedantic) · fmt 0 · doc 0 · `unsafe` 0.

Verified in-trust-domain before coding (committed only synthetic fixtures):
sentinel root `00000000-0000-4000-8000-000000000000` (836 roots); `sender` ∈
{human 4939, assistant 4899}; block inner field names match Code's mapper;
`attachments`/`files` are per-message array fields (not separate records);
`content` is always an array (never a bare string).

---

## Per-row walk

### DT-1 — tolerant deserialization · **done**
`dt_deser_tolerates_unknown_and_absent_fields`. Open-union reused: serde ignores
unknowns, `Option` fields tolerate absence; per-conversation `RawConversation` +
`RawMessage`.

### DT-2 — `sender` → `Role` · **done**
`dt_role_maps_sender`: human→Human, assistant→Assistant. The set is confirmed
closed to those two in-trust-domain; unknown/absent tolerantly → Human (a path
that does not occur in practice — named in *Uncertainty*).

### DT-3 — block mapping (shared) + attachments/files · **done**
`dt_blocks_content_and_attachments`. Content mapped via the **extracted shared
`content.rs`** (text/thinking/tool_use/tool_result; else `Meta`) — block field
names re-confirmed on Desktop. `attachments[]`→`Meta{kind:"attachment"}` and
`files[]`→`Meta{kind:"file"}`, appended *within* the authored turn.

### DT-4 — provenance · **done**
`dt_provenance_account_and_anchor`: `account.uuid`→account, `conversation.uuid`→
anchor; model/cwd/machine `None`. The Desktop side of the sparse union.

### DT-5 — timestamps · **done**
`dt_timestamp_created_updated`: `created_at`→`created`, `updated_at`→`updated`
via `with_updated` (an edited message has created≠updated); absent `updated_at`→
updated=created; bad→`NormalizeError::Timestamp`; missing `created_at`→
`MissingField`.

### DT-6 — threading (sentinel + branches) · **done**
`dt_thread_sentinel_root_and_branches`. Sentinel confirmed
(`00000000-0000-4000-8000-000000000000`)→`Thread::root`; a session-assembly
pre-pass counts children per parent; a message whose parent forks (>1 child) is a
branch head, `child_on_branch`-tagged with its own uuid as `BranchId`. **All
branches kept.**

### DT-7 — kinding + raw_ref · **done**
`dt_kind_all_authored` (all messages → `Authored`) + `dt_raw_ref_desktop_on_every_message`
(`Source::Desktop`, `conversations.json#<conv>/<msg>`). Attachment shape confirmed
per-message → no `Context`/`Event` records, as the plan predicted.

### DT-8 — canonical-path decision + quality floor · **done**
Decision below. Synthetic fixtures only; clippy pedantic `-D warnings` 0; fmt 0;
doc 0; 0 `unsafe`.

---

## Canonical-path decision (DT-8)

**KEEP ALL branch messages at normalize time** (non-lossy, each fork head
`BranchId`-tagged); **defer canonical-path selection (latest-leaf) to arc03.**
Rationale — identical in shape to the Event-retention call:

- **Non-lossy spine.** Every message has a `raw_ref`; dropping superseded
  branches at ingest would be the one lossy step. The 53 branch points in the
  real export are real edit history.
- **Marking vs selecting are different jobs.** slice04 *keeps and tags*; arc03/
  query *selects* the reading path with full information (and can change its mind).
- **Consistency.** Matches Event-keep and monotonic-merge — normalize preserves,
  the consumer filters.

I recommend against latest-leaf-at-normalize. (Either way slice04 keeps all
branches; the decision only governs whether a *later* stage prunes.)

---

## Silent-drop diff (scope-as-specified vs delivered)

| slice-doc "In" item | Delivered? |
|---|---|
| Deserialize conversation + message (open-union) | ✅ DT-1 |
| `sender`→Role; content→Block (reuse); attachments/files→Meta in-turn | ✅ DT-2/3 |
| Provenance (account, anchor; no model/cwd/version) | ✅ DT-4 |
| Timestamps created/updated (with_updated, fallible) | ✅ DT-5 |
| Kinding all Authored; raw_ref Desktop | ✅ DT-7 |
| Threading: sentinel root, keep all branches, BranchId | ✅ DT-6 |
| Canonical-path decision recorded | ✅ DT-8 (keep-all) |
| (Out) dedup/merge, Projects/Memories, arc03 embed filter, canonical-path *selection*, persistence | correctly excluded |

**No silent drops.** 8 opening rows, 8 dispositioned; nothing in "In" skipped,
nothing from "Out" pulled in.

---

## Bubble-up to arc02

**1. Did slice04 deliver the Desktop side?**
Yes. A synthetic Desktop conversation normalizes to `NormalizedMessage`s
(Authored; account provenance; created/updated; sentinel roots; branch trees
kept + tagged; `raw_ref`). **Both sources now feed one model** — slice02 (Code)
and slice04 (Desktop) are symmetric, sharing `NormalizeError`, the slice01 types,
the slice03 `MessageKind`, and now the `content.rs` block mapper.

**2. What the real Desktop data revealed:**
- **Sentinel value pinned:** `00000000-0000-4000-8000-000000000000` (a nil-ish
  UUIDv4), 836 roots. Not null (slice02 already flagged this); now exact and a
  public `SENTINEL_ROOT` const.
- **Block set matches Code** (text/thinking/tool_use/tool_result/token_budget)
  with the same inner field names → the shared mapper is genuinely source-agnostic.
  Desktop blocks carry *many* extra fields (tool_use has `id`/`approval_key`/
  `mcp_server_url`/…, tool_result has `is_error`/`tool_use_id`/`structured_content`)
  that the `Block` model drops — same as Code's finding, so the `tool_use_id`↔`id`
  link is lost on *both* sides now (arc03 concern if tool chains are indexed).
- **`content` is always an array on Desktop** (never a bare string) — simpler
  than Code, where user prompts were bare strings.
- **All Authored, confirmed** — attachments/files are per-message fields, so the
  plan's "no Context records from Desktop" prediction held.

**3. Session-assembly shape — trees vs Code's compaction pre-pass:**
Both sources needed a session-scoped pre-pass (the slice03 finding generalizes),
but they differ: Code's was a **bridge map** (boundary→tail) consumed by a
per-record function; Desktop's is a **child-count over the whole conversation**
consumed inside one per-conversation function. The unifying shape: *the unit of
normalization is the session/conversation, and threading resolves within it.*
**For slice05/arc04:** there is no single shared "session assembler" type yet —
Code and Desktop each do their own pre-pass. If a shared abstraction is wanted,
now (before dedup/merge) is the moment to introduce it; I did **not** build one
(YAGNI for two call sites), but flag it as an arc-level decision.

**4. For slice05 (dedup/merge):**
- **Both sources now produce `NormalizedMessage`s; merge keys on `updated`** —
  Desktop is the source that actually varies `updated` (edits), Code sets
  `updated==created`. The `with_updated` groundwork from slice02 is now exercised.
- **Branch trees reach slice05 un-pruned** (BranchId-tagged). Dedup must decide
  how branches interact with cross-export merge (a re-export may add branches);
  canonical-path selection (arc03) and merge (slice05) both touch the branch set.
- Ids are currently source-local strings (Code uuid, Desktop uuid). slice05's id
  scheme must prevent cross-source collision (its stated job) — `Source` on
  `raw_ref` + the id is available to key on.

**5. Silent-drop diff:** none (table above).

---

## Uncertainty named

- **Unknown-`sender` → Human is a tolerant guess.** The set is empirically
  closed to {human, assistant}, so this arm is unreached; but if a future export
  adds a sender (e.g. `tool`), it would silently become Human. A cheap future
  hardening: map unknown senders to a distinct marker or error.
- **BranchId tags only fork *heads*, not their descendants.** A message directly
  under a fork point is tagged; deeper messages on that branch are not
  (they're plain children of a single-child parent). Full branch-membership
  propagation is arc03's canonical-path work; slice04 marks the divergence points,
  which is the minimum "keep all branches, tag forks" asks for. Flagged so arc03
  knows branch propagation is still owed.
- **Per-conversation, not per-export.** `normalize_desktop_conversation` takes one
  conversation; the export is an array of ~820. The caller (an ingest slice/arc04)
  iterates the array — I did not add an array wrapper (kept the unit clean).

---

## Handoff

Nothing committed — left for the operator's gate. Reproduce from repo root on a
1.85+ toolchain: `cargo build --workspace && cargo test --workspace && cargo
clippy --all-targets -- -D warnings && cargo fmt --check && cargo doc --no-deps`
(all exit 0). CDC then verifies structure/logic and takes each row
`attested → reproduced`.
