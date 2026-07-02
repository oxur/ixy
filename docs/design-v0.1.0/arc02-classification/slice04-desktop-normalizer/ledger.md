# arc02 · Slice 04: Desktop normalizer

## Ledger

_CC fills Status + Evidence (`attested`); CDC reproduces structure/logic + operator/CI
runs cargo gates → `reproduced`. Synthetic fixtures only._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| DT-1 | Desktop deserialize (conversation + message, serde), tolerant to unknown/absent fields | `cargo test dt_deser_*` | serious | slice-doc | open | | open-union, reuse the posture |
| DT-2 | `sender`→`Role` (human→Human, assistant→Assistant); sender set confirmed in-trust-domain | `cargo test dt_role_*` | correctness | slice-doc | open | | |
| DT-3 | `content[]`→`Block` (text/thinking/tool_use/tool_result; else `Meta`); `attachments[]`/`files[]`→`Meta` blocks within the turn | `cargo test dt_blocks_*` | serious | slice-doc | open | | reuse Code block mapping |
| DT-4 | Provenance: `account.uuid`→account, `conversation.uuid`→anchor; model/cwd/version left `None` | `cargo test dt_provenance_*` | serious | slice-doc | open | | Desktop side of sparse union |
| DT-5 | Timestamps: `created_at`→`created`, `updated_at`→`updated` (`with_updated`); jiff parse; failure→error | `cargo test dt_timestamp_*` (incl. bad case) | serious | arc-plan v1.3 | open | | Desktop distinguishes the two |
| DT-6 | Threading: **sentinel root** detected (value confirmed in-trust-domain)→`Thread::root`; else child; **all branches kept**, forks tagged `BranchId` | `cargo test dt_thread_*` | serious | slice-doc | open | | session-assembly seam |
| DT-7 | Kinding: authored turns→`Authored`; every message `raw_ref{Source::Desktop, conv#msg}`; attachment shape confirmed (per-message blocks, not Context records) | `cargo test dt_kind_*`, `dt_raw_ref_*` | serious | slice-doc | open | | non-lossy; expect all Authored |
| DT-8 | Canonical-path decision recorded (keep-all vs latest-leaf); synthetic fixtures; `clippy -D warnings` + `fmt` clean; no `unsafe` | closing report + inspect + clippy/fmt/`grep unsafe` | serious | slice-doc | open | | quality floor |

## What Worked

_(At slice close.)_

## Closure

Closed at commit <pending> on <date>. Verified by: CDC + operator/CI cargo run.
Rows: 8. Done: <n>. Deferred: <n>. No-op: <n>.
Evidence strength: `attested` (CC) → `reproduced` (CDC structure/logic + operator cargo gates).
