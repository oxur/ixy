# arc02 · slice02 — Code normalizer (slice doc)

## Goal

Two things, in order: **(1)** revise the record time model (arc-plan v1.3
decision), then **(2)** implement the **Code normalizer** — a pure function
mapping a parsed Claude Code JSONL record → `NormalizedMessage`. This is the first
slice that consumes *real corpus shapes*, so it's also the first real test of
whether the slice01 types hold up against reality.

Designed against `../../arc01-discovery/corpus-map.md` §2a (Code schema) + §3
(reconciliation) and the slice01 findings. **rust-guidelines** governs. CC
implements; CDC verifies.

## Scope

**In:**

1. **Time-model revision** (opening step):
   - Add `jiff` to `[workspace.dependencies]`.
   - Replace `NormalizedMessage.timestamp` with **flat `created: jiff::Timestamp`
     + `updated: jiff::Timestamp`**. Remove the crate's string `Timestamp` newtype
     (it only backed the message time). Update lib.rs re-exports + slice01's tests
     to the new shape.
2. **Code normalizer** (`ixy-core`):
   - Deserialize Code JSONL records (serde/serde_json) with an **open-union**
     posture — tolerate unknown/absent fields across 10+ CLI versions; do not
     reject on a field the schema drifted.
   - **Disposition all 13 record types** (corpus-map §2a): the 4 envelope types →
     `NormalizedMessage`; the 9 sidecars → metadata-or-skip, each named (no type
     silently unhandled).
   - Map: `type`/`message.role` → `Role`; `message.content[]` → `Block`
     (text/thinking/tool_use/tool_result; unknown → `Meta`); provenance (`cwd` →
     `project_cwd`, `message.model` → `model`, `sessionId`, config-root, leaving
     `account` `None`); threading (`uuid`/`parentUuid`; `parentUuid == null` →
     `Thread::root`; bridge `logicalParentUuid` across compaction); timestamps
     (record `timestamp` → `created`, `updated = created`; parse fallible);
     `raw_ref` (`Source::Code`, a locator) on every produced message.

**Out:** Desktop normalizer (slice03); dedup/merge (slice04); Projects/Memories
(slice05); persistence (arc04); canonical-path (slice03).

## Test-data rule (privacy — non-negotiable)

Tests use **synthetic / redacted fixtures** built to the schema — **never real
conversation content committed to the repo** (the hygiene wall; `users`/tool
output may hold PII/secrets). Fixtures live in-crate or under a gitignored path;
CC may read the real corpus in its trust domain to *shape* fixtures, but commits
only synthetic ones.

## Verification approach

CC implements + self-closes the ledger (`attested`); CDC reproduces what the
sandbox allows (structure/logic by reading; the normalizer's mapping via the
synthetic-fixture unit tests it can reason about) and the operator/CI runs the
cargo gates → `reproduced`.

## Exit criteria

All ledger rows final; time model revised to `jiff` `created`/`updated`; every one
of the 13 Code record types dispositioned (no silent drop); a synthetic Code
record round-trips to a `NormalizedMessage` with correct role/blocks/provenance/
threading/timestamps + a `raw_ref`; `cargo test`/`clippy -D warnings`/`fmt` clean.
