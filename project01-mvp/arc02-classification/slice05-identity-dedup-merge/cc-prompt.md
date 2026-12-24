# CC assignment — arc02 · slice05: identity + dedup + monotonic merge

You are **CC** (implementer). Load the **collaboration-framework** and
**rust-guidelines** (`11-anti-patterns.md`, `05-type-design.md`,
`02-api-design.md`). Ledger discipline; CDC + operator/CI verify. Spec:
`slice-doc.md`; rows: `ledger.md` (MG-1…MG-8).

## The job

The reconciliation slice — fold the two sources' `NormalizedMessage`s into one
deduplicated, monotonically-merged corpus. **Pure, in-memory logic in `ixy-core`;
no persistence** (that's arc04). New module (e.g. `corpus.rs` / `merge.rs`).

- **Identity:** `MessageKey = (Source, MessageId)` — `Eq`/`Hash`, cross-source-safe
  (Code/Desktop uuid namespaces are distinct; source-scoping removes any
  collision). Add `NormalizedMessage::key()`.
- **Merge** (a `Corpus` wrapper over `HashMap<MessageKey, NormalizedMessage>`, or a
  pure fold fn — keep it minimal):
  - **dedup / idempotent** — same batch twice → one entry per key.
  - **superset-merge** — same key, differing `updated` → **later `updated` wins**
    (compare the `jiff::Timestamp`s as instants).
  - **monotonic** — a key already in the corpus but absent from a later batch is
    **kept** (gone-from-export is *not* a delete — the design's deletion inversion).
  - **union across sources** — Code + Desktop batches combine, keyed distinctly.
  - **tiebreak** — same key, same `updated`, different content → a deterministic,
    documented pick (recommend keep-existing; it shouldn't occur in practice).

## Confirm the deferred call (MG-8)

slice03/04 deferred "should the two session-assembly pre-passes be unified?" to this
slice as the third data point. **Merge is per-message by key — it does not
re-assemble sessions or touch threading.** So it's *not* a third consumer; the two
pre-passes stay separate (no premature abstraction — the `fs_index` lesson). State
this explicitly in the closing report.

## rust-guidelines / privacy

`Eq`/`Hash`/`Debug` derives where sensible; no `unsafe`; `clippy --all-targets -D
warnings` (pedantic) + `fmt` clean. Synthetic fixtures only (small hand-built
`NormalizedMessage` sets). **Note:** the workspace MSRV fix (task #16 — let-chain
needs ≥1.88) is being handled separately; don't fold it into this slice unless the
operator says so.

## Reporting (ledger discipline)

1. Evidence at `attested` per row (commit + Verify output).
2. **Per-row walk** in `closing-report.md`; no prose summaries.
3. **Bubble-up to arc02** (Part IV): did slice05 deliver reconciliation; the
   session-assembler verdict (expected: no unification); anything arc03/arc04 should
   know (arc04 persists this corpus; arc03 filters/embeds from it); the silent-drop
   diff. **This is arc02's last slice before slice06** — flag anything the arc close
   (composition rows B-7…B-11) should demonstrate.
4. Name uncertainty; no silent drops — all 8 rows dispositioned.

## Out of scope

Persistence / the store (arc04), canonical-path selection (arc03), Projects/Memories
(slice06), embedding/indexing. Build the merge algorithm + identity, not the store.
