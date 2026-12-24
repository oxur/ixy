# Project01 · ledger

[Plan](project-plan.md) · Migration notes, 2026-12-24

P-1 carries the historical done verdict and an attested pointer to the [arc01 gate](arc01-discovery/closing-report.md#gate). P-2 stays open while [arc02](arc02-classification/ledger.md) is proposed-closed. P-3–P-6 await their arcs. P-7–P-11 await project-scale demonstrations. No project close or fresh acceptance occurred during migration.

## Project ledger

_Definition of done above. Class-(a) rows: each arc closed + composed. Class-(b)
rows: the DoD demonstrated end-to-end, reproduced at project scale. Opens here;
closes (per-row walk) in the project `closing-report.md`._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| P-1 | arc01 discovery closed + composed | ptr: arc01 closing-report | correctness | project-plan | done | `arc01-discovery/closing-report.md` — CLOSED 2026-06-30 (independent subagent gate PASS + operator sign-off); composition A-4/5/6 reproduced (`corpus-map.md`) | attested (arc closing-report) |
| P-2 | arc02 classification closed + composed | ptr: arc02 closing-report | correctness | project-plan | open | | attested |
| P-3 | arc03 analysis closed + composed | ptr: arc03 closing-report | correctness | project-plan | open | | attested |
| P-4 | arc04 storage closed + composed | ptr: arc04 closing-report | correctness | project-plan | open | | attested |
| P-5 | arc05 indexing closed + composed | ptr: arc05 closing-report | correctness | project-plan | open | | attested |
| P-6 | arc06 retrieval closed + composed | ptr: arc06 closing-report | correctness | project-plan | open | | attested |
| P-7 | `ixy ingest` consumes BOTH a Code JSONL tree and a Desktop export into one store | acceptance demo | serious | DoD | open | | reproduce at project scale |
| P-8 | lexical query returns exact-phrase hits with full provenance | acceptance demo | serious | DoD | open | | reproduce at project scale |
| P-9 | semantic query returns meaning-matched hits when exact words differ | acceptance demo | serious | DoD | open | | reproduce at project scale |
| P-10 | multi-account + multi-machine corpora consolidate with dedup | acceptance demo | serious | DoD | open | | reproduce at project scale |
| P-11 | store is app-independent: corpus fully usable with the source apps absent | acceptance demo | serious | DoD | open | | reproduce at project scale |
