# arc02 · slice03 — message classification — CC closing report

**Seat:** CC (implementer). **Date:** 2026-07-01.
**Crate:** `crates/ixy-core` (`taxonomy.rs` +`MessageKind`; `message.rs` `kind`;
`code.rs` reclassification + compaction re-home + `collect_compaction_bridges`).
**Ledger:** 8 rows (M-1…M-8). **Done: 8 · Deferred: 0 · No-op: 0.**
All evidence `attested` by CC; awaiting CDC + operator/CI `reproduced`.

Gate summary (real exit codes): build 0 · test 0 (**22 unit + 2 doctest**) ·
clippy `--all-targets -- -D warnings` 0 (pedantic) · fmt 0 · doc 0 · `unsafe` 0.

---

## Per-row walk

### M-1 — `MessageKind` + `kind` on `NormalizedMessage` · **done**
`MessageKind { Authored, Context, Event }` (`#[non_exhaustive]`, `Copy`, the usual
derives) in `taxonomy.rs`, re-exported. `NormalizedMessage` gains a `kind` field,
a `#[must_use] kind()` accessor, and `with_kind()`; `new()` defaults to
`Authored`. slice01's doctest/tests and slice02's `ctx()` updated. `Debug` shows
`kind`. `cargo build` exit 0.

### M-2 — `user`/`assistant` → `Authored` · **done**
`code_kind_authored`. `kind_of` maps both to `Authored`.

### M-3 — `attachment` → `Context` (kept) · **done**
`code_kind_context` asserts kind `Context` **and** that the attachment's
`Meta{kind:"attachment"}` block is preserved — context is kept, not dropped.

### M-4 — `system` → `Event` · **done**
`code_kind_event` (a `turn_duration` record → `Event`).

### M-5 — compaction bridge re-homed · **done (with a design finding)**
`code_compaction_rehome`. I verified the real threading shape in-trust-domain
first (as instructed): a `compact_boundary` has `parentUuid=null` +
`logicalParentUuid=<pre-compaction tail>`, and the **post-compaction authored
message's `parentUuid` points at the boundary record**. Consequence: re-homing
cannot be done per-record — the post-compaction message doesn't name the tail, only
the boundary. It requires a **session-level** map (`compaction_bridges`:
boundary-uuid → tail-uuid), built by the `collect_compaction_bridges` pre-pass and
carried in `CodeContext`. `thread_of` then re-points a parent that is a known
boundary to the tail, so the authored message chains across the (skipped) `Event`
boundary. The test confirms both the post-message and the boundary thread to
`pre-tail`. **This is a real finding — see bubble-up.**

### M-6 — all 13 still dispositioned, envelope split by kind · **done**
`code_disposition_all_13_types` extended: the envelope loop asserts
assistant/user→`Authored`, attachment→`Context`, system→`Event`; the 9 sidecars
are unchanged; the `match` over `RecordType` is still exhaustive (no `_`).

### M-7 — `Debug` redacts bodies, shows `kind` · **done**
`debug_redacts` extended: a planted secret body is absent from `{:?}` while
`kind`/`Authored` are present. API-18 holds.

### M-8 — Event-retention answered + quality floor · **done**
Decision below. All fixtures synthetic; clippy pedantic `-D warnings` 0; fmt 0;
0 `unsafe`.

---

## Event-retention decision (M-8)

**KEEP `system` records as `Event` messages** (retained, marked non-embeddable) —
do **not** drop pure telemetry. Rationale:

- **Non-lossy is the crate's spine.** Every record already carries a `raw_ref`;
  silently dropping `turn_duration`/`api_error` at normalize time would be the
  one place normalization *isn't* reversible. Keeping them as `Event` preserves
  that invariant.
- **Separation of concerns.** *Marking* (this slice) and *embed-time filtering*
  (arc03) are different jobs. arc03 owns the embed filter and can exclude
  `Event` (and choose about `Context`) with full information; the normalizer
  shouldn't pre-empt that policy by discarding data.
- **Events are queryable signal.** `turn_duration`/`api_error`/`compact_boundary`
  are useful for corpus analytics even if never embedded; dropping them forecloses
  that.

The cost is corpus volume (Event messages are numerous and often empty-blocked).
That is arc03/arc04's filter/storage concern, not a reason to drop at ingest.

---

## Silent-drop diff (scope-as-specified vs delivered)

| slice-doc "In" item | Delivered? |
|---|---|
| `MessageKind` + `kind` field/accessor; slice01/02 tests updated; `Debug` shows kind | ✅ M-1, M-7 |
| Code reclassification (user/assistant→Authored, attachment→Context, system→Event) | ✅ M-2/3/4/6 |
| Compaction bridge re-home (real shape verified first) | ✅ M-5 |
| Event-retention question answered | ✅ M-8 (keep) |
| (Out) Desktop normalizer, dedup/merge, elements, arc03 embed-filter | correctly excluded |

**No silent drops.** 8 opening rows, 8 dispositioned; nothing in "In" skipped,
nothing from "Out" pulled in.

---

## Bubble-up to arc02

**1. Did this slice deliver the kinded model?**
Yes. `NormalizedMessage` carries a `MessageKind`; the Code normalizer marks
authored turns, context, and events; the compaction bridge is re-homed onto the
authored thread. slice04 (Desktop) targets the kinded model from the start.

**2. What the compaction re-home revealed — the load-bearing finding.**
**Per-record normalization is insufficient for threading; a session-scoped
pre-pass is now part of the contract.** The real data (boundary holds the
`logicalParentUuid`; the post-compaction message points at the boundary) means a
message cannot be threaded correctly from its own bytes alone — you must first
scan the session for bridges. I modeled this as `collect_compaction_bridges` +
`CodeContext.compaction_bridges`, so `normalize_code_record` stays per-record but
takes session context. **Implications for the arc:**
- slice04 (Desktop): the Desktop tree also has cross-record threading (parent
  points at sibling messages, branch trees). Expect a similar "assemble the
  session, then resolve threading" shape — the per-record function will need
  session context there too. Budget for a session-assembly seam.
- slice05 (dedup/merge): threading resolution and merge both operate at
  session/corpus scope, not per-record — they may share that assembly step.
- Whoever calls the normalizer (an ingest slice, arc04) must run the pre-pass;
  a caller that forgets it gets *un-re-homed* threading (boundaries stay in the
  chain) — correct-but-not-ideal, not a crash. Worth a note in the ingest API.

**3. Event-retention call:** keep (above). Flagged so arc03 knows the embed
filter is its responsibility and `Event`/`Context`/`Authored` are the levers.

**4. For slice04 (Desktop) specifically:**
- Desktop has **no `system`** → only `Authored` (human/assistant turns) and
  `attachment`→`Context` if Desktop injects context. No `Event` from Desktop.
- Use `with_kind(MessageKind::Context)` for any Desktop injected context;
  everything else is `Authored` (the `new()` default), so Desktop's kinding is
  simpler than Code's.
- Desktop has no compaction boundaries → no bridge pre-pass needed for kind, but
  it *does* have branch trees (its own cross-record threading concern).

**5. Silent-drop diff:** none (table above).

---

## Uncertainty named

- **The re-home is one level deep.** `collect_compaction_bridges` maps a boundary
  to its immediate `logicalParentUuid`; it does not chase a chain of boundaries.
  The real data shows boundaries bridging to real message tails (not other
  boundaries), so one level is correct for what I observed — but I did not prove
  boundaries *never* chain. If a session ever nests compactions such that a
  bridge target is itself a boundary, a message could thread to an `Event`. Low
  likelihood; flagged rather than defended against.
- **`kind_of`'s `_ => Authored` arm** is correct only because just the 4 envelope
  types reach `envelope_to_message`. It's guarded by the caller's `match`, not by
  the type system — a note for anyone who reroutes sidecars through that path.

---

## Handoff

Nothing committed — left for the operator's gate. Reproduce from repo root on a
1.85+ toolchain: `cargo build --workspace && cargo test --workspace && cargo
clippy --all-targets -- -D warnings && cargo fmt --check` (all exit 0). CDC then
verifies structure/logic and takes each row `attested → reproduced`.
