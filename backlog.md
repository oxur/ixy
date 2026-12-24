# ixy backlog

Recorded 2026-12-24 from the [Project01 plan and architecture](project01-mvp/project-plan.md). These are possibilities beyond the current CLI deliverable. No project numbers, implementation assignments or acceptance decisions are attached.

| Candidate | Why it came up | Historical source |
| --- | --- | --- |
| MCP adapter | The architecture places an optional `ixy-mcp` server over `ixy-core`. Separate processes sharing a store explain the filesystem coordination requirement. The MVP roadmap and ledger promise CLI retrieval. | Design §§2, 5 |
| HTTP adapter | Another client could reuse the same core. The original design rejected a mandatory daemon and would reconsider it only if write coordination became painful. | Design §§2, 8 |
| Shared `oxur/fs_index` crate | Let ixy and odm expose their actual shared needs first. Arc04 retains the design question about the interface. Extraction itself remains deferred. | Design §9 |
| Generation over retrieval | The original boundary leaves open a later layer for answering queries from results. Project01 retrieves records. | Project plan, Boundaries |

[Source inventory](project01-mvp/artifacts/migration-inventory.md) · The IDs of later projects remain unassigned.

## Conversation search · 2026-12-24

Observed on `main` at `132280867e69d91b9f25f08c8fd0b342dab1efb5` with Rust 1.100.1. Local checks used synthetic input only.

### Desktop messages can lose their searchable text

**Open · compatibility risk.** In `crates/ixy-core/src/desktop.rs`, `RawMessage` reads `content` but ignores the flattened `text` field. Against the release library, pass the following single conversation to `normalize_desktop_conversation`.

```json
{"uuid":"conv","chat_messages":[{"uuid":"d1","created_at":"2023-01-01T00:00:00Z","sender":"human","text":"sample desktop text"}]}
```

The result is one message with zero blocks. Adding `"content":[]` gives the same result. A control with `"content":[{"type":"text","text":"sample desktop text"}]` yields the expected text block. A search over normalized blocks could therefore miss a match. Frequency in real exports is unknown.

Decide how to handle missing or empty structured content when flattened text exists. Cover both cases and a message with both representations. Preserve structured blocks and avoid duplicate hits.

### Searching an archive still requires an external reader

**Planned capability · [Project01](project01-mvp/project-plan.md), arcs04–06, [P-7–P-9](project01-mvp/ledger.md).** The locked release build succeeds. Cargo lists only a library and the composition test. The public API normalizes individual Code records and Desktop conversations, then supports in-memory iteration and key lookup. There is no executable to load a directory or export, find matching text and show the surrounding conversation. Keep the existing roadmap and gates. A filesystem search can cover this use case in the interim.
