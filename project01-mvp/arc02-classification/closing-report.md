# arc02 — classification — closing report (composition + bubble-up to project)

**Assembled by:** CDC (planned + verified every slice). **Status:** **PROPOSED-CLOSED,
pending** (a) an operator full-workspace cargo run on ≥1.88 reproducing B-4/B-5/B-6 +
the composition demo, (b) an independent gate, (c) operator sign-off. **Date:** 2026-07-03.

## Capability, restated + verdict

> A single **normalized record model** reconciling Claude Code + Claude Desktop into
> one uniform representation, plus a **classifier/normalizer** for either source —
> with sparse-union provenance, identity + dedup keys, and monotonic-merge semantics.
> Output: Rust types + normalizers in `ixy-core`, `raw_ref` back to bedrock.

**Verdict: delivered** (pending gate). Both sources normalize to `NormalizedMessage`
(kinded, sparse-union provenance, non-lossy `raw_ref`, jiff timestamps); a one-rule
`Corpus` merge dedups monotonically; `Project`/`Memory`/`SessionMeta` entities model
the surrounding context. The composition demo drives it end-to-end.

## Slice walk (6 = arc-plan breakdown incl. the v1.6 insert; no silent drop)

| Slice | Outcome | Close |
|-------|---------|-------|
| slice01 — record model | ✅ delivered | CLOSED (operator cargo) |
| slice02 — Code normalizer (+ jiff time model) | ✅ delivered | CLOSED (operator cargo) |
| slice03 — message classification *(inserted v1.6)* | ✅ delivered | CLOSED (operator cargo) |
| slice04 — Desktop normalizer | ✅ delivered | CDC-verified; cargo folds into the arc run |
| slice05 — identity + dedup + merge | ✅ delivered | CDC-verified; cargo folds into the arc run |
| slice06 — non-message elements | ✅ delivered | CDC-verified; MSRV fix landed; cargo folds into the arc run |

6 planned (5 original + the v1.6 message-classification insert), 6 delivered. No silent drop.

## Composition check (B-7…B-11 — reproduced at arc scale)

`crates/ixy-core/tests/composition.rs` — five tests over synthetic fixtures, driving
only the public API (zero new library code needed — evidence the per-slice API is
composable, not just individually correct):

- **B-7** `b7_both_sources_into_one_corpus` — Code + Desktop → one `Corpus` with both `Source`s. ✅
- **B-8** `b8_sparse_union_provenance` — Code msg model+cwd Some/account None; Desktop msg the mirror, in one demo. ✅
- **B-9** `b9_dedup_monotonic_newer_wins` — idempotent re-merge; omitted key retained (monotonic); newer `updated` won. ✅
- **B-10** `b10_non_lossy_raw_ref` — every message *and* entity has a non-empty `raw_ref`. ✅
- **B-11** `b11_taxonomy_kinds_bridge_entities_exclusions` — all three `MessageKind`s; post-compaction msg threads to the tail (not the boundary); 3 entities extract; an excluded sidecar is absent from the `SessionMeta` fold. ✅

Composition verdict: the six slices **recompose** into the capability. Evidence is
`attested` (CC ran 5/5 green on 1.90 + 1.93); it becomes `reproduced` on the operator's
full-workspace run.

## Accumulated arc-plan changes (v1.1 → v1.11)

Tracked in the arc-plan version history: the **jiff two-timestamp** decision (v1.3),
the **envelope-classification** decision + the **slice03 insert & renumber** (v1.5/v1.6),
the **session-assembly** contract refinement (v1.7), the **canonical-path KEEP-ALL** call
(v1.9), the **MSRV** finding + fix (v1.9/v1.11), and the **session-assembler
non-unification** resolution (v1.10). Each surfaced by a slice's bubble-up, dispositioned,
not dropped.

## Bubble-up to the project

**1. Delivered its capability per `project-plan.md`?** Yes — arc03 (analysis) and arc04
(storage) now build on one normalized, deduplicated, kinded corpus + entities.

**2. Revealed that the project plan didn't anticipate?** (All absorbed; no new arc, no
roadmap change.)
- **Normalization is two-phase** (per-record + a session-scoped pre-pass) — arc04's
  ingest must run the pre-pass; skipping it degrades threading (doesn't crash).
- **Ingest-ergonomics seam (confirmed by the composition demo):** `extract_session_meta`
  needs `(SessionId, CodeSidecar)` pairs, but `CodeSidecar` dropped its `sessionId`
  (slice02). A real ingest caller must re-derive it per line. **arc04 should decide**
  whether `CodeSidecar`/`CodeOutcome::Sidecar` carries its `sessionId` so the pairing is
  free.
- **Entities sit alongside messages** — arc04 persists both; arc03 embeds by `MessageKind`
  (Authored + optionally Context; never Event) + decides on entities.
- **MSRV verify** — declared `1.88` verified on 1.90; a **1.88-pinned CI job** would make
  it exactly-reproduced (recommended with the CI).

**3. Silent-drop diff at arc scale:** none — 6 planned slices, 6 delivered; the composition
demo covers all five class-(b) rows.

## Gate

**Independent gate: PASS WITH NOTES** (fresh-context subagent, 2026-07-03; read-only —
verified by reading source + artifacts, no cargo). Confirmed: the five composition tests
are substantive (each traced to the implementation, none tautological — incl. B-8's
across-sources mirror, the bridge re-home to the tail, and the present-in-pairs/absent-in-
entity exclusion); slice walk 6/6 (no silent drop); bubble-up claims artifact-backed;
verdict honestly hedged. Two notes (both minor, neither blocks):

1. **Desktop branch survival** is present in the fixture but not asserted at arc scale
   (covered by slice04's own tests).
2. **Cross-source union** (same uuid from Code + Desktop → two keys) is reproduced only in
   slice05's `mg_union_sources` unit test, **inherited** by the arc demo rather than
   reproduced in it.

**Disposition (operator's call):** add two assertions to `composition.rs` — both Desktop
branch leaves survive the merge, and a shared-uuid Code+Desktop pair yields two keys — so
the arc-scale demo *reproduces* (not inherits) every class-(b) property. Cheap; recommended
for a clean reproduce. (Alternatively, accept the notes: the properties ARE slice-tested.)

**Still pending:** (a) operator full-workspace cargo run on ≥1.88 → reproduces B-4/B-5/B-6 +
the composition demo (+ the two added assertions, if taken); (b) operator sign-off. On
close: arc ledger B-1…B-12 → done; project ledger **P-2 → done**; **arc03 (analysis) activates**.
