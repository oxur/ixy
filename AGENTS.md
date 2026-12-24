# ixy repository guidance

`ixy` is a local Rust CLI for retrieving conversations across accounts and
machines. The corpus is X and the query is Y. The goal is to recover as much
mutual information I(X;Y) as possible through lexical, semantic and graph search.

## Commit attribution

Every assistant-authored commit on implementation and planning branches must
end with both trailers below, together and separated from the message body by
a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Inspect the index and working tree before editing. Preserve unrelated work and
existing staging boundaries. Stage only the intended paths and use explicit
paths with `git commit --only` when other changes are present.

## Planning and review

Load `$collaboration-framework` for substantial work. Before planning or closing
work, read the installed project-management `guides/README.md` and follow its
routes for layout, ledgers, evidence and review.

Planning lives on the orphan `planning` branch in `.worktrees/planning/`.
Keep source and user documentation in the implementation checkout. Never merge
the planning branch into an implementation branch.

- Start with [Project01's plan and architecture](.worktrees/planning/project01-mvp/project-plan.md)
  and [project ledger](.worktrees/planning/project01-mvp/ledger.md).
- Keep a dedicated `ledger.md` beside each `project-plan.md`, `arc-plan.md` and
  `slice-plan.md`. Preserve issued `cc-prompt.md` files and number follow-ups
  `cc-prompt-iterationNN.md` in the slice directory.
- Keep supporting records in `artifacts/` at the scale that owns them. Put
  future candidates in [.worktrees/planning/backlog.md](.worktrees/planning/backlog.md).
- Consult the [migration inventory](.worktrees/planning/project01-mvp/artifacts/migration-inventory.md)
  for historical paths, evidence grades and discrepancies. Old prompts and
  proposed close reports do not authorize new work.

Duncan is the Operator and owns scope, access and sign-off. In the default
two-contributor workflow, CDC plans and reviews, and CC implements, tests and
reports evidence. A contributor cannot independently accept their own work.
Check the closing report and verification record before treating a gate as
closed. Slice results alone do not establish arc composition.

## Rust implementation and tests

The root Cargo manifest defines a virtual workspace. The current member is
`crates/ixy-core/`. Keep the record model and normalizers independent of CLI
and server dependencies. Keep delivery adapters thin.

Use Rust for application code and tests. Keep unit tests near the behavior they
exercise and public API integration tests in the owning crate's `tests/`
directory. Use synthetic fixtures. When the CLI exists, exercise its compiled
binary in end-to-end tests. Reserve `examples/` for small demonstrations of
public APIs. Keep application logic and test harnesses in their own modules.

Follow the workspace's declared Rust version and lint settings. Unsafe code
is forbidden. For implementation work, check the applicable plan and ledger
for the exact build, test, Clippy, formatting and documentation gates. Record
the toolchain and distinguish local results from independent reproduction.

## Corpus access and privacy

Treat `workbench/` as ignored, private scratch space. Never commit raw exports,
ZIP archives, machine inventories, conversation or memory content, credentials,
personal identifiers or tool output containing private data. This applies to
all branches, including planning. Review Markdown and examples for sensitive
content before transferring them. Keep sensitive bodies out of logs and
`Debug` output.

Discovery and ingest against protected paths such as `~/.claude` and
`~/Library/Application Support/Claude` require Operator-authorized access.
When CDC cannot access a source, CC performs the authorized work in the
Operator's trust domain and shares only reviewed, redacted findings through
`workbench/`. A role assignment alone grants no access.

The [corpus map](.worktrees/planning/project01-mvp/arc01-discovery/slice03-corpus-map/artifacts/corpus-map.md)
documents two source kinds.

- **Claude Code** stores per-session JSONL under each configuration root's
  `projects/` directory. Directory encoding is lossy. Read the authoritative
  `cwd` from records and never reconstruct it from directory names.
- **Claude Desktop** uses asynchronous per-account JSON exports supplied by
  the Operator. Preserve source-specific provenance and leave absent fields
  unset.
