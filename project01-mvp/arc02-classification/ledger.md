# arc02-classification · ledger

[Plan](arc-plan.md) · Migration notes, 2026-12-24

**Proposed-closed only.** B-1–B-3 retain the recorded gates. B-4–B-12 remain open. A slice ledger's done entries can precede independent acceptance. See [source reconciliation](../artifacts/migration-inventory.md#classification) and the [draft gate](closing-report.md#gate).

| Open rows | What the record supports |
| --- | --- |
| B-4, B-5, B-6 | Desktop, merge and entity reviews cover structure and logic. The last review is staged on main. Operator workspace results remain pending. |
| **B-7** | The ledger requires real records. The demo assignment requires synthetic fixtures and the observed test uses them. No amendment found. |
| **B-8** | Model, cwd and account are checked. Version is missing from the assertions. |
| **B-9** | Synthetic overlapping Code batches exercise replay, retention and newer-wins. The same-ID cross-source assertion is absent. |
| **B-10** | Nonempty locators do not demonstrate the requested raw round trip. |
| **B-11** | The sample exercises kinds, bridge, entities and an exclusion. Full taxonomy, Desktop block coverage, sentinel checks and fork survival are not demonstrated at this scale. |
| **B-12** | The version history and draft record findings. The final disposition remains open. |

The [runsheet](artifacts/arc-close-runsheet.md) calls for an Operator workspace run on Rust ≥1.88. Exact 1.88 reproduction is optional there. The [addendum](artifacts/arc-close-composition-addendum-prompt.md) addresses two notes. Neither the choice between adding those assertions and accepting the notes nor final sign-off is recorded. The draft's read-only independent review does not settle the conflicting gate language or the gaps above. No run, amendment or gate decision occurred in Part I.

## Arc Ledger

> Opens now with class-(b) composition rows from the capability; accrues class-(a)
> slice-closed + class-(c) bubble-up rows as slices close. Class-(b) rows are
> **reproduced at arc scale** — an end-to-end normalize demonstration on real sample
> records, never inherited from the slices. Closes in `arc02-classification/closing-report.md`.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| B-1 | slice01 (record model) closed | ptr: slice01 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure/invariants + operator cargo run (build ✓ / test ✓ 7+2 / clippy pedantic -D warnings ✓); `fmt --check` attested (paste typo). slice01 CLOSED | gated 2026-06-30 |
| B-2 | slice02 (Code normalizer) closed | ptr: slice02 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure+logic + operator cargo run (build ✓ / test ✓ 17+2 / clippy pedantic -D warnings ✓ / fmt --check ✓). slice02 CLOSED | gated 2026-07-01 |
| B-3 | slice03 (message classification) closed | ptr: slice03 cdc-verification | correctness | arc-plan | done | reproduced: CDC structure/logic + operator cargo run (build ✓ / test ✓ 22+2 / clippy pedantic -D warnings ✓ / fmt ✓). slice03 CLOSED | gated 2026-07-01 |
| B-4 | slice04 (Desktop normalizer) closed | ptr: slice04 cdc-verification | correctness | arc-plan | open | attested: CC 8/8; CDC reproduced structure/logic (`slice04-desktop-normalizer/cdc-verification.md`); cargo exit-codes pending operator. **CDC finding: MSRV inaccurate (let-chain needs ≥1.88, manifest says 1.85) — see v1.9** | → done when cargo gates reproduce |
| B-5 | slice05 (identity/dedup/merge) closed | ptr: slice05 cdc-verification | correctness | arc-plan | open | attested: CC 8/8; CDC reproduced structure/logic (`slice05-identity-dedup-merge/cdc-verification.md`); cargo exit-codes pending operator | → done when cargo gates reproduce |
| B-6 | slice06 (non-message elements) closed | ptr: slice06 cdc-verification | correctness | arc-plan | open | attested: CC 8/8; CDC reproduced structure/logic (`slice06-non-message-elements/cdc-verification.md`); MSRV fix (task #16) landed (`rust-version = "1.88"`); cargo folds into the arc-close run | → done at arc close |
| B-7 | **Compose:** a real Code record AND a real Desktop message both normalize to the same `NormalizedMessage` type end-to-end | arc-scale demo: normalize sample records from each source | serious | arc-plan | open | | reproduce at arc scale |
| B-8 | **Compose:** provenance sparse-union is faithful per source (Code fills model/cwd/version; Desktop fills account; each leaves the other's fields `None`) | arc-scale demo: inspect normalized provenance from each source | serious | arc-plan | open | | reproduce at arc scale |
| B-9 | **Compose:** dedup/monotonic-merge — an overlapping re-export yields a superset-merge (no dupes, no deletions) | arc-scale demo: normalize two overlapping exports; assert merge | serious | arc-plan | open | | reproduce at arc scale |
| B-10 | **Compose:** normalization is non-lossy — every record carries a `raw_ref`; bedrock is recoverable | arc-scale demo: round-trip a sample record to its raw bedrock | serious | arc-plan | open | | reproduce at arc scale |
| B-11 | **Compose:** the full corpus-map taxonomy is dispositioned (all 13 Code types, all Desktop block types, sentinel roots, branches) + `MessageKind` assigned (authored/context/event) | arc-scale: coverage check vs corpus-map §2 + kind | serious | arc-plan | open | | reproduce at arc scale |
| B-12 | bubble-up findings dispositioned | ptr: arc-plan change-log | correctness | bubble-up | open | | accrues as slices close |
