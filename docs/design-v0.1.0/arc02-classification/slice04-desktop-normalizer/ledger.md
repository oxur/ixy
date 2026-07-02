# arc02 · Slice 04: Desktop normalizer

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| DT-1 | Desktop deserialize (conversation + message, serde), tolerant to unknown/absent fields | `cargo test dt_deser_*` | serious | slice-doc | done | attested: `dt_deser_tolerates_unknown_and_absent_fields` — conversation + message with unknown fields and absent `updated_at` normalizes. serde ignores unknowns; `Option` fields tolerate absence. | open-union, reuse the posture |
| DT-2 | `sender`→`Role` (human→Human, assistant→Assistant); sender set confirmed in-trust-domain | `cargo test dt_role_*` | correctness | slice-doc | done | attested: `dt_role_maps_sender` — human→Human, assistant→Assistant. **Sender set confirmed in-trust-domain = exactly {human, assistant}** (4939/4899); unknown/absent tolerantly → Human. | |
| DT-3 | `content[]`→`Block` (text/thinking/tool_use/tool_result; else `Meta`); `attachments[]`/`files[]`→`Meta` blocks within the turn | `cargo test dt_blocks_*` | serious | slice-doc | done | attested: `dt_blocks_content_and_attachments` — content mapped via the **shared** `content.rs` mapper (extracted from Code; block field names re-confirmed on Desktop in-trust-domain); attachment→`Meta{kind:"attachment"}` + file→`Meta{kind:"file"}` appended within the turn. | reuse Code block mapping |
| DT-4 | Provenance: `account.uuid`→account, `conversation.uuid`→anchor; model/cwd/version left `None` | `cargo test dt_provenance_*` | serious | slice-doc | done | attested: `dt_provenance_account_and_anchor` — `account.uuid`→account, `conversation.uuid`→anchor; model/cwd/machine `None`. | Desktop side of sparse union |
| DT-5 | Timestamps: `created_at`→`created`, `updated_at`→`updated` (`with_updated`); jiff parse; failure→error | `cargo test dt_timestamp_*` (incl. bad case) | serious | arc-plan v1.3 | done | attested: `dt_timestamp_created_updated` — edited msg has created≠updated (`with_updated`); absent `updated_at`→updated=created; bad→`NormalizeError::Timestamp`; missing `created_at`→`MissingField`. | Desktop distinguishes the two |
| DT-6 | Threading: **sentinel root** detected (value confirmed in-trust-domain)→`Thread::root`; else child; **all branches kept**, forks tagged `BranchId` | `cargo test dt_thread_*` | serious | slice-doc | done | attested: `dt_thread_sentinel_root_and_branches`. **Sentinel confirmed in-trust-domain = `00000000-0000-4000-8000-000000000000`** (836 roots). Session-assembly pre-pass counts children/parent; sentinel→root; fork children (parent w/ >1 child) → `child_on_branch` tagged with the message uuid as `BranchId`; all branches kept. | session-assembly seam |
| DT-7 | Kinding: authored turns→`Authored`; every message `raw_ref{Source::Desktop, conv#msg}`; attachment shape confirmed (per-message blocks, not Context records) | `cargo test dt_kind_*`, `dt_raw_ref_*` | serious | slice-doc | done | attested: `dt_kind_all_authored` (all 4 → Authored) + `dt_raw_ref_desktop_on_every_message` (`Source::Desktop`, `conversations.json#<conv>/<msg>`). **Attachment shape confirmed in-trust-domain**: per-message array fields, not separate records → all Authored, no Context/Event. | non-lossy; expect all Authored |
| DT-8 | Canonical-path decision recorded (keep-all vs latest-leaf); synthetic fixtures; `clippy -D warnings` + `fmt` clean; no `unsafe` | closing report + inspect + clippy/fmt/`grep unsafe` | serious | slice-doc | done | attested: **decision = KEEP ALL branches** at normalize (non-lossy, `BranchId`-tagged); latest-leaf selection deferred to arc03 (closing report §Canonical-path). All fixtures synthetic; `clippy --all-targets -- -D warnings` (pedantic) 0; `fmt --check` 0; `cargo doc` 0; 0 `unsafe`. | quality floor |

## What Worked

- **Verify-first paid off three times.** The sentinel value
  (`00000000-0000-4000-8000-000000000000`), the closed `sender` set, and the
  per-message attachment shape were all confirmed against the mounted export
  before coding — each became a grounded fact, not a guess. The attachment check
  in particular *confirmed the plan's prediction* (all Authored, no Context).
- **Extracted the block mapper to `content.rs`** so Code and Desktop share one
  source of truth — the reuse the spec asked for, made structural (they can't
  drift). slice02's tests still pass unchanged (they call the public fn).
- **Conversation = the session-assembly unit.** The slice03 finding (threading
  is session-scoped) landed cleanly here: a whole conversation is one call, the
  child-count pre-pass finds forks, and threading resolves in one pass.
- **Desktop is genuinely simpler than Code** — no sidecars, no string-content,
  all Authored, sender closed to two values — so the normalizer is a
  straight-line map once the shapes were confirmed.
- **Caught a `cargo doc` failure** (a `MessageKind` intra-doc link unresolvable
  in `desktop.rs`'s namespace) via the doc gate; fixed with `crate::`-qualified
  links. The `deny(broken_intra_doc_links)` lint earned its keep.

## Closure

Closed at commit <pending operator gate> on 2026-07-02. Verified by: CDC + operator/CI (pending).
Rows: 8. Done: 8. Deferred: 0. No-op: 0.
Evidence strength: all rows `attested` (CC) — awaiting CDC (structure/logic) +
operator/CI cargo gates (`build`/`test` 30 unit + 2 doctest/`clippy -D warnings`
pedantic/`fmt --check`/`doc`, all exit 0 locally) → `reproduced`.
