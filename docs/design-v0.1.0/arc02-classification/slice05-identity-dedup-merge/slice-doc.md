# arc02 · slice05 — identity + dedup + monotonic merge (slice doc)

## Goal

Reconcile the two normalized sources into **one deduplicated, monotonically-merged
corpus**: a cross-source **identity** key, a **merge** that is idempotent
(re-ingesting a batch changes nothing), keeps the **newer** version on collision
(max `updated`), and is **monotonic** (a message once seen is never dropped, even
if a later export omits it — the deletion-inversion the design committed to). This
is the merge *logic* in `ixy-core`; **persistence is arc04** — slice05 is a pure,
in-memory algorithm + identity types.

Designed against `../../arc01-discovery/corpus-map.md` §4 (dedup/identity, monotonic
merge) and slice02/04's `NormalizedMessage`. **rust-guidelines** governs. CC
implements; CDC verifies.

## Scope

**In:**

- **Identity** — a `MessageKey` = `(Source, MessageId)`. Cross-source-safe (Code and
  Desktop uuid namespaces are distinct; source-scoping removes any theoretical
  collision). `Eq`/`Hash`. Derivable from a message (`msg.key()`).
- **Merge** — a pure function / `Corpus` collection that folds batches of
  `NormalizedMessage` into a keyed set:
  - **dedup / idempotent:** the same batch twice → one copy each.
  - **superset-merge:** same key, differing `updated` → the **later `updated`**
    wins (a Desktop re-export with an edited message; `updated` is now a real
    `jiff::Timestamp`, compared as an instant — the reason slice02·v1.3 went
    structured).
  - **monotonic:** a key in the existing corpus but absent from a later batch is
    **retained** (gone-from-export ≠ delete).
  - **union across sources:** Code + Desktop batches combine, keyed distinctly.
- Deterministic tiebreak for the (rare) same-key-same-`updated`-different-content
  case (documented — e.g. keep-existing).

**Out:** persistence / the on-disk store (arc04); canonical-path selection (arc03);
Projects/Memories (slice06); any embedding/indexing.

## The session-assembler question resolves here

slice03/04 flagged: revisit whether the two session-assembly pre-passes (Code's
bridge-map, Desktop's child-count) want a shared abstraction, using slice05 as the
third data point. **Expected answer: no** — merge operates **per-message by key**;
it does not re-assemble sessions or touch threading (each message already carries
its resolved `Thread`). So merge is *not* a third consumer of session assembly, and
the two pre-passes stay un-unified (the `fs_index`-style "extract only on a real
third use" discipline). Confirm this in the closing report.

## Open questions (resolve in this slice)

- **Same-key, same-`updated`, different content** — deterministic pick (recommend
  keep-existing; content divergence at identical `updated` shouldn't occur, so a
  stable rule + a note is enough).
- **`Corpus` shape** — a `HashMap<MessageKey, NormalizedMessage>` wrapper vs a plain
  merge fn. Keep it minimal; arc04 decides persistence.

## Test-data rule

Synthetic fixtures only (small hand-built `NormalizedMessage` sets — no real content).

## Verification approach

CC implements + self-closes (`attested`); CDC reproduces structure/logic by reading
+ reasons over the synthetic merge tests; operator/CI runs the cargo gates →
`reproduced`.

## Exit criteria

All ledger rows final; `MessageKey` identity + a merge that is idempotent,
newer-wins, monotonic, and source-unioning, all pinned by synthetic tests; the
session-assembler question answered; `cargo test`/`clippy -D warnings`/`fmt` clean.
