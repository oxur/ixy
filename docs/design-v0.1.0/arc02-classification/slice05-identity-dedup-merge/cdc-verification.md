# arc02 · slice05 — identity + dedup + monotonic merge — CDC verification

**Seat:** CDC (independent verifier). **Date:** 2026-07-02. **Verifies:** CC's
closing ledger (MG-1…MG-8, all `attested`) against the actual source (`corpus.rs`).
**Verdict:** **reproduced by reading; correct.** Cargo exit-code rows attested,
pending operator run. No defects. The two uncertainties are acceptable; the MSRV
item is now on the **arc-close critical path** (below).

## Per-row verdict

| Row | CDC | Note |
|-----|-----|------|
| MG-1 identity | **reproduced** | `MessageKey{source, id}` `Eq`/`Hash`; `key()` derives it; source-scoping makes equal-uuid-different-source two keys **by construction** (no runtime guard). |
| MG-2 idempotent | **reproduced** | `insert` replaces only on **strictly** later `updated`; equal → keep existing → re-merge is a no-op. |
| MG-3 newer-wins | **reproduced** | `message.updated() > existing.updated()` on `jiff::Timestamp` (`Ord` = instant compare). |
| MG-4 monotonic | **reproduced** | `insert` has no removal path — `Occupied` only maybe-replaces, `Vacant` inserts. Absent-in-later-batch is retained. |
| MG-5 union | **reproduced** | distinct `Source`-scoped keys → Code+Desktop same-uuid = two entries. |
| MG-6 tiebreak | **reproduced** | same key + `updated` → keep existing (strict `>`); test reads the block text (not redacted `Debug`) — a real check, not vacuous. |
| MG-7 pure/in-memory | **reproduced** | imports only `std::collections` + `crate::`; no I/O; API `Corpus::{new,insert,merge,get,len,is_empty,iter}` + `FromIterator`. |
| MG-8 session-assembler | **reproduced (verdict)** / cargo attested | verdict **NO unification** — merge is per-`MessageKey`, touches neither assembly nor threading (each message carries its resolved `Thread`) → not a third consumer. Synthetic; clippy/fmt/doc/unsafe clean. |

The "one rule, four properties" design is correct and I concur it's the right
shape — each property is a corollary of *strict-greater replace*, not a separate
branch, which is why it's ~10 lines and hard to get wrong.

## Uncertainty dispositions

- **Tiebreak order-dependent** (same-key/same-`updated`/different-content). Acceptable
  — different content should imply a different `updated`, so this is a theoretical
  corner; keep-existing is deterministic *given insertion order*, and documented.
  If it ever matters, a content-hash tiebreak is the upgrade. Tracked, not fixed
  (correctly).
- **`Corpus` is unordered** (`HashMap`). Acceptable — any ordered view (by time, by
  thread) is a consumer/arc03 concern; the corpus is a keyed set, not a sequence.

## MSRV — now on the arc-close critical path

CC correctly carried my slice04 finding forward: the workspace needs Rust **≥1.88**
(slice04's let-chain), while the manifest still says `1.85`. slice05 adds no new
pressure (no let-chains; ran on 1.93). **The consequence for the arc close:** the
composition demo (B-7…B-11) is a *reproduced-at-arc-scale* row — it must actually
**run** — and it won't run on the declared 1.85. So **task #16 must land before the
arc02 close** (bump `rust-version` to `1.88` + add the MSRV-verify step). Flagging it
as a close blocker, not just a cleanup.

## Gate

**slice05 proposed-closed.** Structure/logic reproduced; cargo exit-code rows need
an operator run → **B-5 → done**. arc02 now at **5/6**; **slice06 (Projects/Memories)
remains**, then the arc close — which needs (a) slice06 closed, (b) task #16 (MSRV)
landed so the composition demo runs on the declared toolchain, (c) the class-(b)
composition rows reproduced (both sources → one merged corpus; sparse-union
provenance; monotonic merge; non-lossy `raw_ref`; full taxonomy + `MessageKind`).
No defects.
