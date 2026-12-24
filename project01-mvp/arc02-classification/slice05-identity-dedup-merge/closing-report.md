# arc02 · slice05 — identity + dedup + monotonic merge — CC closing report

**Seat:** CC (implementer). **Date:** 2026-07-02.
**Crate:** `crates/ixy-core` (new `corpus.rs`; `NormalizedMessage::key()` added).
**Ledger:** 8 rows (MG-1…MG-8). **Done: 8 · Deferred: 0 · No-op: 0.**
All evidence `attested` by CC; awaiting CDC + operator/CI `reproduced`.

Gate summary (real exit codes): build 0 · test 0 (**36 unit + 2 doctest**) ·
clippy `--all-targets -- -D warnings` 0 (pedantic) · fmt 0 · doc 0 · `unsafe` 0.

---

## Per-row walk

### MG-1 — cross-source identity · **done**
`MessageKey { source: Source, id: MessageId }` derives `Eq`/`Hash`;
`NormalizedMessage::key()` returns `(source, id)`. `mg_key_from_message_and_distinct_across_sources`
confirms the same uuid from Code vs Desktop yields **different** keys.

### MG-2 — idempotent dedup · **done**
`mg_idempotent`: merging the same batch twice → one entry (equal `updated` is not
greater → keep-existing).

### MG-3 — superset-merge (newer wins) · **done**
`mg_newer_wins`: a later `updated` replaces; an older one does not overwrite the
newer entry. Compared as `jiff::Timestamp` instants (`Ord`).

### MG-4 — monotonic · **done**
`mg_monotonic`: a key absent from a later batch is retained — merge only
inserts/updates, never removes (the deletion inversion).

### MG-5 — union across sources · **done**
`mg_union_sources`: the same uuid from both sources → two entries, keyed
distinctly by `Source`.

### MG-6 — tiebreak · **done**
`mg_tiebreak`: same key + same `updated` + different content → keep existing
(verified by reading the block's `text` field, since `Debug` redacts bodies).
Documented on `Corpus::insert`.

### MG-7 — pure/in-memory, minimal API · **done**
`corpus.rs` imports only `std::collections` + `crate::` — no `std::fs`/`File`/I/O.
API: `Corpus::{new, insert, merge, get, len, is_empty, iter}` + `FromIterator`;
`MessageKey::{new, source, id}`. Persistence is arc04's.

### MG-8 — session-assembler question + quality floor · **done**
Verdict below. Synthetic fixtures; clippy pedantic 0; fmt 0; doc 0; 0 `unsafe`.

---

## Session-assembler verdict (MG-8) — the deferred call resolved

**NO unification. The two session-assembly pre-passes stay separate.**

slice03 (Code's `compact_boundary` bridge-map) and slice04 (Desktop's child-count
fork detection) each flagged: revisit unifying them, using slice05 as the third
data point. The answer is **no**, and slice05 is *not* the third data point that
would justify a shared abstraction — because **merge does not do session
assembly at all**. It operates **per-message, keyed by `MessageKey`**; each
`NormalizedMessage` already carries its *resolved* `Thread` (computed by its
source normalizer). Merge never re-threads, never re-roots, never looks at a
sibling. So there are still only **two** consumers of session assembly (the two
normalizers), and they remain legitimately different (a bridge-map vs a
child-count — different problems). Extracting a shared "session assembler" now
would be premature — the "extract on a *real* third use" discipline (the
`fs_index` lesson) says wait. If arc03's canonical-path work or arc04's ingest
becomes a genuine third consumer, revisit then.

---

## Silent-drop diff (scope-as-specified vs delivered)

| slice-doc "In" item | Delivered? |
|---|---|
| `MessageKey = (Source, MessageId)`, Eq/Hash, `msg.key()` | ✅ MG-1 |
| dedup / idempotent | ✅ MG-2 |
| superset-merge (newer `updated` wins) | ✅ MG-3 |
| monotonic (retain gone-from-batch) | ✅ MG-4 |
| union across sources | ✅ MG-5 |
| deterministic tiebreak (documented) | ✅ MG-6 |
| pure/in-memory, minimal `Corpus` | ✅ MG-7 |
| session-assembler question answered | ✅ MG-8 (no unification) |
| (Out) persistence, canonical-path, Projects/Memories, embedding | correctly excluded |

**No silent drops.** 8 opening rows, 8 dispositioned; nothing in "In" skipped,
nothing from "Out" pulled in.

---

## Bubble-up to arc02 — **the last message-pipeline slice (slice06 still remains)**

**1. Did slice05 deliver reconciliation?**
Yes. Both sources' `NormalizedMessage`s fold into one `Corpus` with cross-source
identity and a monotonic, idempotent, newer-wins, source-unioning merge. arc02's
reconciliation is complete: **one model, one merged corpus, from two sources.**

**2. Session-assembler verdict:** no unification (above) — as the plan expected.

**3. For arc03 / arc04:**
- **arc04 persists this `Corpus`.** It is a plain `HashMap<MessageKey,
  NormalizedMessage>` today; the store will need a stable serialization of
  `MessageKey` (source + id) as the primary key. `MessageKey` is `Hash`/`Eq` but
  not yet `Serialize` — arc04 adds that (serde derives) when it designs the store.
- **arc03 filters/embeds from the corpus** by `MessageKind` (Authored embeds;
  Context/Event are marked-not-dropped) and picks the canonical reading path over
  the kept branch tree (BranchId-tagged). Both are *consumer* decisions the
  merge deliberately does not make.
- **Merge order caveat:** the keep-existing tiebreak is order-dependent *only* in
  the same-key/same-`updated`/different-content case, which shouldn't occur (see
  Uncertainty). If arc04 ever needs order-independent merge, switch the tiebreak
  to a content-hash rule.

**4. What the arc close (composition rows B-7…B-11) should demonstrate** — flagged
now, since this is arc02's last implementation slice:
- **B-7** (both sources → same type end-to-end): normalize a synthetic Code
  record *and* a synthetic Desktop conversation, merge into one `Corpus`, show
  uniform `NormalizedMessage`s. All the pieces now exist.
- **B-8** (provenance sparse-union faithful per source): Code fills
  model/cwd/config-root, Desktop fills account — assert both in a merged corpus.
- **B-9** (monotonic merge, no dupes/deletions): an overlapping re-export →
  superset-merge; `mg_monotonic`/`mg_newer_wins`/`mg_idempotent` are the unit-level
  evidence, but the arc demo should run it end-to-end across both sources.
- **B-10** (non-lossy: every message a `raw_ref`): holds by construction (the
  slice01 invariant); demo a round-trip pointer.
- **B-11** (full taxonomy dispositioned + `MessageKind` assigned): all 13 Code
  types (slice02), Desktop blocks/sentinel/branches (slice04), kinds (slice03) —
  the arc demo should tick each against corpus-map §2.
- **Note the MSRV blocker (task #16):** the arc's cargo composition demo needs a
  ≥1.88 toolchain until the slice04 let-chain is resolved — the arc close should
  confirm task #16 landed so composition runs on the declared MSRV.

**5. Silent-drop diff:** none (table above).

---

## Uncertainty named

- **Tiebreak is order-dependent in one non-occurring case.** Same key + same
  `updated` + different content resolves to "whichever the corpus already holds,"
  which depends on merge order. This cannot happen if `updated` is a faithful
  edit clock (different content ⇒ different `updated`), and both sources set
  `updated` from the source timestamp — so the case is theoretical. A
  content-hash tiebreak would make it order-independent; I judged that
  over-engineering for a case that shouldn't arise, and documented the rule
  instead. Flag for arc04 if deterministic-across-order merge becomes a
  persistence requirement.
- **`Corpus` is unordered** (`HashMap`). `iter()` yields no guaranteed order.
  Any ordered view (by time, by thread) is a consumer/arc03 concern; the merge
  set is identity-keyed, not sequence-keyed.

---

## Handoff

Nothing committed — left for the operator's gate. Reproduce from repo root on a
**≥1.88** toolchain (until task #16 lands): `cargo build --workspace && cargo
test --workspace && cargo clippy --all-targets -- -D warnings && cargo fmt
--check && cargo doc --no-deps` (all exit 0). CDC then verifies structure/logic
and takes each row `attested → reproduced`. This completes the message
normalize/merge pipeline; **slice06 (non-message elements — Projects/Memories,
Code sidecars) still remains** before the arc-close composition pass (B-7…B-11).
