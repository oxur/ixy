# arc02 · slice06 — non-message elements — CC closing report

**Seat:** CC (implementer). **Date:** 2026-07-03.
**Crate:** `crates/ixy-core` (new `entities.rs`; `ProjectId`/`DocId` newtypes;
workspace MSRV → 1.88).
**Ledger:** 8 rows (PM-1…PM-8). **Done: 8 · Deferred: 0 · No-op: 0.**
All evidence `attested` by CC; awaiting CDC + operator/CI `reproduced`.

Gate summary (real exit codes): build 0 · test 0 (**42 unit + 2 doctest**) ·
clippy `--all-targets -- -D warnings` 0 (pedantic) · fmt 0 · doc 0 · `unsafe` 0.
Also **build+test 0 on Rust 1.90** (nearest installed ≥ the declared MSRV 1.88).

---

## Disposition table (operator-confirmed, PM-1)

Confirmed **as recommended** by the operator this session. Every "exclude" is
**non-lossy** — the element stays in the raw bedrock, it just isn't a first-class
entity.

| Element | Source | Disposition |
|---|---|---|
| Projects (`prompt_template` + `docs[]`) | Desktop | **INCLUDE** → `Project` |
| Memory (`memories.json`) | Desktop | **INCLUDE** → `Memory` (per account) |
| Titles (`ai-title`, `custom-title`) | Code | **INCLUDE** → `SessionMeta.title` |
| PR links (`pr-link`) | Code | **INCLUDE** → `SessionMeta.pr_links` |
| Agent names (`agent-name`) | Code | **INCLUDE** → `SessionMeta.agent_names` |
| `last-prompt` | Code | **EXCLUDE** |
| TransientState (`mode`/`permission-mode`/`queue-operation`/`file-history-snapshot`) | Code | **EXCLUDE** |
| `history.jsonl` | Code | **EXCLUDE** |
| `sessions/*.json` | Code | **EXCLUDE** |

---

## Per-row walk

### PM-1 — disposition table confirmed · **done**
Operator confirmed as-recommended (the AskUserQuestion gate this session). Table
above; exclusion rationales below.

### PM-2 — `Project` entity + extractor · **done**
`pm_project_extract`. `Project { id: ProjectId, name, description,
prompt_template, docs: Vec<ProjectDoc { id: DocId, filename, content,
created_at }>, raw_ref }`; `extract_project` over Desktop `projects/*.json`.
Shape confirmed in-trust-domain.

### PM-3 — `Memory` entity + extractor · **done**
`pm_memory_extract`. `memories.json` is an **array** → `extract_memory` returns
`Vec<Memory>`. `account_uuid`→account, `conversations_memory` (string),
`project_memories` (**object** → `serde_json::Value`). Verified shape
in-trust-domain — the object-vs-string detail would have been a bug if assumed.

### PM-4 — `SessionMeta` fold · **done**
`pm_session_meta_fold`. `extract_session_meta` takes `(SessionId, CodeSidecar)`
pairs and folds by session: `Title`→title (last-wins), `PrLink`/`AgentName`→
appended; excluded sidecars ignored; output sorted by session id for determinism.

### PM-5 — exclusions documented · **done**
See §Exclusions.

### PM-6 — `raw_ref` on every entity · **done**
`pm_raw_ref_on_entities`. Project→`Desktop / projects/<uuid>.json`;
Memory→`Desktop / memories.json#<account>`; SessionMeta→`Code / session:<id>`.
Non-lossy, same invariant as messages.

### PM-7 — tolerant deserialization · **done**
`pm_deser_tolerant`: unknown fields ignored, absent optionals defaulted, missing
required `uuid` → `MissingField`. Synthetic fixtures only.

### PM-8 — quality floor + MSRV · **done**
clippy pedantic `-D warnings` 0 (one documented `#[allow(clippy::struct_field_names)]`
on `Memory` — its fields mirror the `memories.json` schema verbatim); fmt 0; doc
0; 0 `unsafe`. **Task #16 landed**: workspace `rust-version = "1.88"` (edition
2024). Verified build+test on **1.90** (caveat: exact 1.88 not installed).

---

## Exclusions (PM-5) — recorded, not built; **exclude ≠ delete**

All remain in the raw bedrock (archives / JSONL), reachable by a future
`raw_ref`; they are simply not modeled as first-class queryable entities.

- **`last-prompt`** — a resume marker; its text is redundant with the session's
  own prompt messages (already normalized in slice02).
- **TransientState** (`mode`, `permission-mode`, `queue-operation`,
  `file-history-snapshot`) — UI/transient session state with no retrieval value.
- **`history.jsonl`** — a thin global prompt-timeline index; the prompts already
  live in the session messages, so it is redundant, not new content.
- **`sessions/*.json`** — REPL/environment state, not transcripts.

---

## Silent-drop diff (scope-as-specified vs delivered)

| slice-doc "In" item | Delivered? |
|---|---|
| Confirm disposition table | ✅ PM-1 |
| `Project` + extractor | ✅ PM-2 |
| `Memory` + extractor | ✅ PM-3 |
| `SessionMeta` fold | ✅ PM-4 |
| `raw_ref` on every kept entity | ✅ PM-6 |
| Excluded elements documented | ✅ PM-5 |
| Tolerant deser, synthetic fixtures | ✅ PM-7 |
| MSRV (task #16) + quality floor | ✅ PM-8 |
| (Out) persistence, embedding, entity cross-ingest merge | correctly excluded |

**No silent drops.** 8 opening rows, 8 dispositioned; nothing in "In" skipped,
nothing from "Out" pulled in.

---

## Bubble-up to arc02 — **the final slice**

**1. Did slice06 deliver the entity model?**
Yes. The three kept entities (`Project`, `Memory`, `SessionMeta`) are modeled and
extracted, each with a `raw_ref`; the four excluded elements are documented and
remain in bedrock. This closes the "what is the corpus made of" question:
**messages (slices 02–05) + these surrounding-context entities.** arc02's slice
work is complete (6/6).

**2. What the composition demo (B-7…B-11) should exercise** — this is the last
slice, so, concretely:
- **B-7** normalize a synthetic Code record + a synthetic Desktop conversation →
  one `NormalizedMessage` type; merge into a `Corpus`.
- **B-8** provenance sparse-union: Code fills model/cwd/config-root; Desktop fills
  account; each leaves the other's `None`.
- **B-9** monotonic merge across an overlapping re-export (no dupes, no deletions).
- **B-10** non-lossy: every message *and every entity* carries a `raw_ref`.
- **B-11** full taxonomy dispositioned — all 13 Code types + `MessageKind`
  (slices 02–03), Desktop blocks/sentinel/branches (slice04), **plus the
  non-message entities + the four documented exclusions (slice06)**. The arc's
  coverage check against corpus-map §2 **and §6–7** should now tick entities too.
- The demo **must run on the declared toolchain** — task #16 landed here
  (MSRV 1.88), so B-7…B-11 can reproduce at arc scale without the let-chain
  breaking a ≥1.88 build.

**3. For arc03 / arc04:**
- **arc04 persists entities alongside messages.** Entities are not keyed into the
  `Corpus` (that is message-only); arc04's store needs a separate entity space
  (keyed by `ProjectId` / `AccountId` / `SessionId`). Entity cross-ingest merge
  (mirroring slice05's rule) is explicitly deferred — flag if a re-export changes
  a Project/Memory.
- **arc03 embeds** Project `prompt_template` + doc contents (high-signal), and can
  choose about `Memory`; `SessionMeta` is a label/provenance index, likely a
  filter facet rather than embedded text.

**4. Silent-drop diff:** none (table above).

---

## Uncertainty named

- **`SessionMeta.title` last-wins loses the ai-vs-custom distinction.** slice02's
  `CodeSidecar::Title` folded both `ai-title` and `custom-title` into one variant,
  so this fold cannot prefer a user's `custom-title` over the auto `ai-title`; it
  takes whichever appears last in the stream. If that preference matters,
  slice02's `Title` variant would need to carry which kind it was. Low stakes;
  flagged.
- **Entity extractors are per-file/per-blob, no cross-ingest merge.** A second
  export with an edited Project or Memory yields a second entity; there is no
  monotonic merge for entities yet (out of scope). arc04 decides if/when to
  mirror slice05's rule.
- **MSRV verified on 1.90, not exactly 1.88.** The only >1.85 feature used is
  let-chains (stabilized 1.88); 1.90 (nearest installed) builds+tests clean. A CI
  job pinned to 1.88 would make this `reproduced` rather than strongly-attested.

---

## Handoff

Nothing committed — left for the operator's gate. Reproduce from repo root on a
≥1.88 toolchain: `cargo build --workspace && cargo test --workspace && cargo
clippy --all-targets -- -D warnings && cargo fmt --check && cargo doc --no-deps`
(all exit 0). CDC then verifies structure/logic and takes each row
`attested → reproduced`. **This is arc02's last slice** — with it closed, the arc
close (composition rows B-7…B-11 + the independent gate) is CDC's assembly job.
