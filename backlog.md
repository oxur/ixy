# ixy backlog

Recorded 2026-12-24 from the [Project01 plan and architecture](project01-mvp/project-plan.md). These are possibilities beyond the current CLI deliverable. No project numbers, implementation assignments or acceptance decisions are attached.

| Candidate | Why it came up | Historical source |
| --- | --- | --- |
| MCP adapter | The architecture places an optional `ixy-mcp` server over `ixy-core`. Separate processes sharing a store explain the filesystem coordination requirement. The MVP roadmap and ledger promise CLI retrieval. | Design §§2, 5 |
| HTTP adapter | Another client could reuse the same core. The original design rejected a mandatory daemon and would reconsider it only if write coordination became painful. | Design §§2, 8 |
| Shared `oxur/fs_index` crate | Let ixy and odm expose their actual shared needs first. Arc04 retains the design question about the interface. Extraction itself remains deferred. | Design §9 |
| Generation over retrieval | The original boundary leaves open a later layer for answering queries from results. Project01 retrieves records. | Project plan, Boundaries |

[Source inventory](project01-mvp/artifacts/migration-inventory.md) · The IDs of later projects remain unassigned.
