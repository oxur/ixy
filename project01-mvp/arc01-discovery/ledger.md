# arc01-discovery · ledger

[Plan](arc-plan.md) · Migration notes, 2026-12-24

The [arc gate](closing-report.md#gate) records PASS WITH NOTES, the volume correction, and Operator sign-off. All six historical statuses stand. See the [map](slice03-corpus-map/artifacts/corpus-map.md) and [evidence limitations](../artifacts/migration-inventory.md#discovery), including the partial reproduction on F-8 and the historic trust boundary.

## Arc ledger

_Capability above. Opens here; closes (per-row walk) in
`arc01-discovery/closing-report.md`. Class-(b) composition rows are reproduced at
arc scale, never inherited._

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| A-1 | slice01 (code-jsonl) closed cleanly | ptr: slice01 cdc-verification | correctness | arc-plan | done | slice01/cdc-verification.md — gated closed 2026-06-30 | attested |
| A-2 | slice02 (desktop-export) closed cleanly | ptr: slice02 cdc-verification | correctness | arc-plan | done | slice02/cdc-verification.md — gated closed 2026-06-30 (all 10 rows reproduced) | attested |
| A-3 | slice03 (corpus-map) closed cleanly | ptr: slice03 closing-report | correctness | arc-plan | done | slice03 doer-closed (`slice03-corpus-map/closing-report.md`, 6/6); reproduced at arc gate | gated 2026-06-30 |
| A-4 | corpus map documents BOTH sources' record schemas + content-block shapes | read map; cross-check against slice findings | serious | arc-plan | done | reproduced: `corpus-map.md` §2a/§2b vs slice01/02 findings (subagent gate PASS) | gated 2026-06-30 |
| A-5 | every DoD provenance dimension (account/machine/config-root/model/time/project/session) traces to a concrete field in ≥1 source | walk each dimension → field in the map | serious | arc-plan | done | reproduced: `corpus-map.md` §3a mapping table (subagent gate PASS) | gated 2026-06-30 |
| A-6 | arc02 normalized schema is draftable citing ONLY the corpus map (no re-spelunking) | demonstration: draft schema skeleton from map alone | serious | arc-plan | done | reproduced: `corpus-map.md` §3b NormalizedMessage skeleton (subagent gate PASS) | gated 2026-06-30 |
