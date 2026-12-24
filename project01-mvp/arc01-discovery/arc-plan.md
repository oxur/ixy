# arc01 — discovery (arc plan)

**2026-12-24 migration.** Closed 2026-06-30. The final [gate](closing-report.md#gate) and [ledger](ledger.md) supersede the opening table's ready and blocked labels. [Discovery history](artifacts/2026.06.30-discovery-corpus-structure.md) explains the source choices. [Corpus map](slice03-corpus-map/artifacts/corpus-map.md) is the synthesis delivered to arc02.

| Slice | Historical disposition | Evidence |
| --- | --- | --- |
| [slice01-code-jsonl](slice01-code-jsonl/slice-plan.md) | Closed · CDC review with limited reproduction | [Ledger](slice01-code-jsonl/ledger.md) · [Report](slice01-code-jsonl/closing-report.md) · [Review](slice01-code-jsonl/cdc-verification.md) |
| [slice02-desktop-export](slice02-desktop-export/slice-plan.md) | Closed · CC verified CDC's work | [Ledger](slice02-desktop-export/ledger.md) · [Report](slice02-desktop-export/closing-report.md) · [Review](slice02-desktop-export/cdc-verification.md) |
| [slice03-corpus-map](slice03-corpus-map/slice-plan.md) | Closed via arc gate · CDC synthesis | [Ledger](slice03-corpus-map/ledger.md) · [Report](slice03-corpus-map/closing-report.md) · [Arc gate](closing-report.md#gate) |

## Historical plan

## Capability statement

A **complete, reproduced map of the corpus**: every source enumerated, each
source's on-disk / export format and record schema documented, volumes and
time-span measured, and the provenance fields identified — sufficient to design
the normalized record model (arc02) *without further spelunking*. The arc
delivers knowledge, not code: its artifact is the corpus map plus throwaway
recon scripts in `workbench/`.

## Slice breakdown

| Slice | Scope (one line) | Load-bearing for | Status |
|-------|------------------|------------------|--------|
| **slice01 — code-jsonl** | Characterize the Claude Code JSONL corpus (schema, record types, provenance, content blocks, volumes) on this machine. | slice03, arc02 | open set written; ready for CC |
| **slice02 — desktop-export** | Characterize a Claude Desktop account export (archive structure, conversation/message schema, provenance). | slice03, arc02 | blocked: needs an export download |
| **slice03 — corpus-map** | Synthesize 01+02 into one corpus-map doc the arc02 schema is written against. | arc02 | blocked: needs 01 + 02 |

Sizing: each slice is comfortably one-context. slice01 is a CC content pass
against a known directory; slice02 is the same against a downloaded archive;
slice03 is synthesis (CDC-led).

## Dependencies

- **Consumes:** the directory inventories already in `workbench/`
  (`dot-claude-dir-inventory.txt`, `claude-app-supp-dir-inventory.txt`) and the
  structural findings (`2026.06.30-discovery-corpus-structure.md`).
- **Leaves for arc02:** the normalized-schema design keys off slice03's map —
  especially the rule that `cwd` (from records), not the dir name, is the project
  provenance key.

## Ledger navigation

See the [dedicated ledger](ledger.md) for the original criteria, statuses and evidence.

## Version History

### 2026-12-24 · Part I migration

Separated the ledger and added navigation and source context. No change to historical scope, decisions or gates.

### v1.2 — 2026-06-30
**arc01 CLOSED.** Independent gate PASS WITH NOTES (fresh-context subagent; the one
actionable note — missing per-source volumes — fixed in `corpus-map.md` §1). Operator
([name withheld]) signed off. A-1…A-6 → done; project ledger P-1 → done; arc02 (classification)
activated.

### v1.1 — 2026-06-30
slice02 + slice03 closed; arc **proposed-closed pending independent gate**. A-2 done
(CC-verified); A-3 slice03 doer-closed; composition rows A-4/A-5/A-6 reproduced via
`corpus-map.md` §2/§3a/§3b. Arc `closing-report.md` written (composition check +
project bubble-up); 3/3 slices delivered, no silent drops, no arc-plan change. Gate
requested of operator / fresh context.

### v1.0 — 2026-06-30
Initial arc plan. Three slices (code-jsonl, desktop-export, corpus-map). Arc
ledger opened (A-1..A-6). slice01 open set authored; slices 02–03 listed but not
yet detailed (plan late, plan deep).
