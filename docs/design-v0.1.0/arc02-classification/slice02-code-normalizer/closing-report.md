# arc02 · slice02 — Code normalizer — CC closing report

**Seat:** CC (implementer). **Date:** 2026-07-01.
**Crate:** `crates/ixy-core` (new modules `code.rs`, `error.rs`; time-model
revision to `message.rs`/`ids.rs`/`lib.rs`).
**Ledger:** 10 rows (C-1…C-10). **Done: 10 · Deferred: 0 · No-op: 0.**
All evidence `attested` by CC; awaiting CDC + operator/CI `reproduced`.

Gate summary (real exit codes): `cargo build --workspace` 0 · `cargo test
--workspace` 0 (**17 unit + 2 doctest**) · `cargo clippy --all-targets -- -D
warnings` 0 (pedantic) · `cargo fmt --check` 0 · `cargo doc --no-deps` 0 ·
`unsafe` code lines 0.

---

## Per-row walk

### C-1 — time-model revision · **done**
`jiff` added to `[workspace.dependencies]` and `ixy-core`. `NormalizedMessage`
now has flat `created: jiff::Timestamp` + `updated: jiff::Timestamp`; `new()`
takes `created` and sets `updated == created` (Code reality; arc-plan v1.3);
`with_updated()` added for Desktop. The string `Timestamp` newtype is removed
from `ids.rs` and the re-export; slice01's message tests/doctest updated to the
new shape (parse via `jiff`). `cargo build` exit 0.

### C-2 — tolerant deserialization · **done**
`code_deser_tolerates_unknown_and_absent_fields` passes. Open-union is
structural: serde ignores unknown fields, `Option` fields map missing→`None`, and
`RecordType` has `#[serde(other)] Unknown`. No custom deserializer.

### C-3 — role mapping · **done**
`code_role_maps_type_and_role`: user→Human, assistant→Assistant, system→System,
attachment→System. `message.role` is preferred (`user`/`human`→Human, etc.),
falling back to the record `type`. **See bubble-up:** attachment/system as
"messages" is a loose fit.

### C-4 — block mapping · **done (grounded)**
`code_blocks_maps_content_types` (text/thinking/tool_use/tool_result + an unknown
`token_budget`→`Meta`) and `code_blocks_string_content_is_single_text`. The inner
field names were **verified against the real corpus** (not just inferred):
`text.text`, `thinking.thinking`, `tool_use.name`+`input`, `tool_result.content`
— confirmed by `jq` over `~/.claude/projects` in-trust-domain; **no real content
committed**.

### C-5 — provenance mapping · **done**
`code_provenance_maps_fields`: `cwd`→`project_cwd`, `message.model`→`model`,
`sessionId`→anchor, `config_root`+`machine` from `CodeContext`, `account` left
`None`. The Code side of the sparse union.

### C-6 — threading + compaction bridge · **done**
`code_thread_root_child_and_compaction_bridge`: `parentUuid==null`→root,
`parentUuid`→child, and (`parentUuid==null` AND `logicalParentUuid` present)→
bridged child via `parent_uuid.or(logical_parent_uuid)` — a post-compaction
record is not mis-read as a root.

### C-7 — timestamp parsing · **done**
`code_timestamp_parses_and_errors`: good→`created==updated==parsed`; bad→
`NormalizeError::Timestamp` (`#[from] jiff::Error`); absent→`MissingField`.

### C-8 — all 13 types dispositioned · **done**
`code_disposition_all_13_types` exercises every type + an unknown. The `match`
over `RecordType` is **exhaustive with no `_`** — a new variant would fail to
compile — so no type is silently unhandled. 4 envelope→`Message`; 9 sidecar→named
`CodeSidecar` (Title×2, LastPrompt, AgentName, PrLink, TransientState×4); unknown
→`UnknownType` carrying the string.

### C-9 — raw_ref on every message · **done**
`code_raw_ref_on_every_message`: every produced message carries
`RawRef{Source::Code, "<source_file>#<uuid>"}`, built unconditionally.

### C-10 — synthetic fixtures + quality floor · **done**
All fixtures are synthetic inline JSONL literals (fake ids/paths/bodies) —
**no real conversation content in the repo**. `clippy --all-targets -- -D
warnings` (pedantic) 0; `fmt --check` 0; `cargo doc` 0; 0 lines of `unsafe`
(`unsafe_code = "forbid"`).

---

## Silent-drop diff (scope-as-specified vs delivered)

| slice-doc "In" item | Delivered? |
|---|---|
| Time-model revision (jiff, flat created/updated, drop string Timestamp) | ✅ C-1 |
| Tolerant serde deserialization (open-union) | ✅ C-2 |
| Disposition all 13 record types, each named | ✅ C-8 |
| Role / Block / Provenance / Threading / Timestamp mapping | ✅ C-3…C-7 |
| `raw_ref` on every message | ✅ C-9 |
| Synthetic fixtures only; clippy/fmt/no-unsafe | ✅ C-10 |
| (Out) Desktop normalizer, dedup/merge, Projects/Memories, persistence | correctly excluded |

**No silent drops.** 10 opening rows, 10 dispositioned; nothing in "In" skipped,
nothing from "Out" pulled in.

---

## Bubble-up to arc02

**1. Did slice02 deliver the Code side?**
Yes. `normalize_code_record` maps any of the 13 Code record types to either a
`NormalizedMessage` or a named `CodeSidecar`, tolerant to version drift, with
every message carrying provenance, threading, parsed timestamps, and a `raw_ref`.
It's the first real test of the slice01 types against real corpus shapes — and
they largely held.

**2. What did real records reveal that the plan/types didn't fully anticipate?**

- **"Envelope" ≠ "conversational message" — the biggest finding.** corpus-map §2a
  labels `attachment` and `system` as envelope (provenance-bearing), and this
  slice maps them to `NormalizedMessage` as instructed. But in the real corpus,
  `system` is dominated by `turn_duration` / `api_error` / `compact_boundary`
  (structural/telemetry, often *no* content), and `attachment` is injected
  context (task reminders, file dumps), not authored turns. Forcing them to
  messages yields role=System messages with a single `Meta` block or **zero
  blocks**. **arc02 should decide** whether some envelope types belong in a
  metadata channel (like the sidecars) rather than the message stream — this
  affects corpus quality and what arc03 embeds. I implemented per spec and am
  flagging rather than deviating unilaterally.
- **`compact_boundary` is both a "system message" and a threading marker.** The
  logicalParentUuid bridge lands on a `system` record that also becomes a
  message. So the same record is simultaneously structural glue and content.
  Related to the point above.
- **Zero-block messages are now real.** `system` turn_duration → a message with
  an empty `blocks` vec. Valid per the type, but arc03 chunking must skip these.
- **`Role::Tool` is never produced by Code.** Tool calls/results are *blocks*
  inside assistant/user turns, not a message role. `Role::Tool` may be dead for
  Code (and possibly Desktop) — worth confirming before treating it as load-bearing.
- **Dropped-on-the-floor block metadata:** `tool_use` carries `id`/`caller` and
  `tool_result` carries `tool_use_id`/`is_error` in the real data; the `Block`
  model keeps only name/input and output. The `tool_use_id`↔`id` link (call↔result
  within a turn) is currently lost — may matter for arc03 if tool chains are
  indexed. Flagging, not fixing (out of slice scope).

**3. Flags for slice03 (Desktop):**
- `NormalizeError` is shared and ready (`#[from]` serde_json + jiff); reuse it.
- Use `NormalizedMessage::new(...).with_updated(updated_at_parsed)` — Desktop is
  the source that actually distinguishes `created_at`/`updated_at` (slice04
  merges on `updated`).
- Desktop roots are a **sentinel** parent, not null → detect the sentinel and
  call `Thread::root()` (don't reuse Code's null-check).
- Desktop `content` is always an array; `sender` ∈ {human, assistant} only (no
  system/tool) → simpler role mapping.

**4. Silent-drop diff:** none (table above).

---

## Uncertainty named

- **Attachment/system block derivation is best-effort.** For records without
  `message.content` I map `attachment`→one `Meta` block and system top-level
  `content`→blocks, else empty. This is a reasonable reading of the discovery
  data, not a spec'd mapping; if arc02 reclassifies these types (point 1 above),
  this code changes with it.
- **Sidecar payloads are captured minimally.** `CodeSidecar` keeps the title /
  prompt / name / PR-url string; it does not model session-id association or the
  richer sidecar fields. Slice05 (Projects/Memories) and any metadata store will
  extend this — for slice02 the bar is "named, not dropped," which is met.

---

## Handoff

Nothing committed — left for the operator's gate. Reproduce from repo root on a
1.85+ toolchain: `cargo build --workspace && cargo test --workspace && cargo
clippy --all-targets -- -D warnings && cargo fmt --check` (all exit 0). CDC then
verifies structure/logic and takes each row `attested → reproduced`.
