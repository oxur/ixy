# arc02 · slice04 — Desktop normalizer — CDC verification

**Seat:** CDC (independent verifier). **Date:** 2026-07-02. **Verifies:** CC's
closing ledger (DT-1…DT-8, all `attested`) against the actual source (`desktop.rs`,
`content.rs`). **Verdict:** **implementation reproduced by reading; correct.** Cargo
exit-code rows attested, pending operator run. **One CDC finding (MSRV — workspace
level, not slice04 behavior)** + bubble-up dispositions below.

## Per-row verdict

| Row | CDC | Note |
|-----|-----|------|
| DT-1 deserialize | **reproduced** | `RawConversation`/`RawMessage` all-`Option` + serde ignores unknowns; tolerant. |
| DT-2 sender→Role | **reproduced** | `assistant`→Assistant, else Human; sender set confirmed {human,assistant} in-trust-domain. |
| DT-3 blocks | **reproduced** | uses shared `content::blocks_from_content`; attachments→`Meta{kind:"attachment"}`, files→`Meta{kind:"file"}` appended in-turn. |
| DT-4 provenance | **reproduced** | `account.uuid`→account, `conversation.uuid`→anchor; model/cwd/version/machine `None`. |
| DT-5 timestamps | **reproduced** | `created_at`→created (fallible), `updated_at`→updated via `with_updated`; absent updated → new()'s default (=created). |
| DT-6 threading | **reproduced** | `SENTINEL_ROOT` const (`00000000-…`) → root; child-count pre-pass tags fork children `child_on_branch(BranchId)`; all branches kept. |
| DT-7 kinding + raw_ref | **reproduced** | all Authored (attachments are per-message fields, confirmed); `raw_ref{Source::Desktop, conv#msg}` on every message. |
| DT-8 canonical + floor | **reproduced (decision)** / cargo attested | KEEP-ALL branches (concur); synthetic fixtures; `unsafe`-forbid holds; clippy/fmt/doc exit-0 attested. |

Shared-mapper extraction (`content.rs`, `pub(crate)`) verified — Code and Desktop
call the one mapper; they cannot drift. slice02 tests still green (they call the
public path). Good structural reuse.

## CDC finding — declared MSRV is inaccurate (workspace-level)

`desktop.rs` uses a **let-chain** (`if let Some(parent) = … && !is_sentinel(parent)`),
which stabilized in **Rust 1.88** (edition 2024). The workspace declares
`rust-version = "1.85"`. So the crate's true MSRV is **≥ 1.88**, and it will **not
compile on 1.85**. This slipped through because every gate run has been on a
"1.85+" (i.e. current, ≥1.88) toolchain — **the 1.85 claim was asserted, never
reproduced.** Not a slice04 behavior defect; a manifest-accuracy defect.

**Disposition (operator's call, recommended):** bump `rust-version` to `"1.88"`
(accurate + simplest — 1.88 is old by 2026), *or* refactor the let-chain to nested
`if let` if a 1.85 floor genuinely matters. **Either way, add an MSRV-verify step**
(a CI job building with the pinned toolchain, or `cargo-msrv verify`) so the claim
is *reproduced*, not asserted — otherwise it drifts again silently. Recorded for
arc02 (affects the workspace manifest, so it's arc-scope, not slice-scope).

## Bubble-up dispositions

- **Session-assembly not unified** (Code = bridge-map pre-pass; Desktop = child-count
  pre-pass). CC didn't build a shared "session assembler" — **correct (YAGNI)**: the
  two pre-passes compute genuinely different things; a shared type over two callers
  would be premature abstraction (same lesson as the `fs_index` defer). **Revisit at
  slice05** (dedup/merge is the third session-scope consumer — if a real shared shape
  appears there, extract *then*, shaped by three real uses). Tracked.
- **`tool_use_id`↔`id` link dropped** — already tracked (slice02 finding 3); arc03
  concern if tool chains are indexed; `raw_ref` preserves recoverability.
- **`BranchId` tags fork heads, not descendants** — acceptable: the full tree is
  intact via `parent_id`, so arc03 computes canonical paths from the structure;
  fork-head tags are the divergence hints. Noted.
- **Unknown-`sender`→Human** — acceptable: the real set is closed to {human,
  assistant}, so the fallback never fires on real data; it's pure drift-tolerance.

## Composition milestone

Both sources now produce `NormalizedMessage` via symmetric normalizers sharing
`NormalizeError`, the slice01 types, `MessageKind`, and `content.rs`. arc02's
class-(b) rows B-7 (both normalize to one type) and B-8 (sparse-union faithful)
are now *demonstrable* — they reproduce at the **arc close**, not per-slice, but the
pieces are in place.

## Gate

**slice04 proposed-closed.** Structure/logic reproduced; cargo exit-code rows need
an operator run → **B-4 → done**. **MSRV finding** to disposition (bump to 1.88 +
add MSRV verification) — arc-scope. Other bubble-ups dispositioned/tracked; no
behavior defects.
