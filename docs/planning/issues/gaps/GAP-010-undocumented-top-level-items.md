---
id: GAP-010
type: gap
title: "2,534 top-level items have no doc comment or source page"
status: resolved
resolution: delivered
priority: medium
area: docs
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/documentation.md, DEC-0022]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-18
---

# GAP-010: 2,534 top-level items have no doc comment or source page

## Current state

2,534 top-level items, mostly private helpers, have no `///` comment and therefore no page under `docs/src/`. They are listed as `doc` and `page` entries in `scripts/source/baseline.txt`.

## Desired state

Every top-level item has a `///` comment and a page (docs/rules/documentation.md). Write the comment, run `python3 scripts/source/pages.py`, and delete both baseline entries.

## Impact

Agents and readers cannot find what a private helper is for without reading its body.

## Resolution

Open.

## Progress (2026-12-05)

The missing doc comments and docs/src pages that the source check reported are added (37 comments,
162 pages). The items still exempt in the baseline stay open until their entries are removed (DEC-0028).

## Progress (2026-12-07)

Crate done: `studyfrog-achieve` (1 `doc` entry before, 0 after; `stats_of` documented, page
`docs/src/studyfrog_achieve/stats/function_stats_of.md`). `studyfrog-board` and `studyfrog-ext` also
had one entry each and are the next candidates. Remaining `doc` entries in the workspace: 2142
(`page` entries: 2142). Gate: `cargo test`, `cargo clippy -D warnings` and `cargo fmt --check` for the
crate, and `scripts/source/check_source.py`, pass on Windows; the Linux gate was not run.

## Progress (2026-12-16, GAP-010 after the GAP-009 merge)

`scripts/source/baseline.txt` has 1,345 `doc` entries and 1,345 `page` entries, down from 2,142 on 2026-12-07. The remaining undocumented items are still listed, and their slices were blocked by the 150-line limit until the split
landed. Re-running the documentation slices on the new layout is the next step. Status stays `planned`.

## Progress (2026-12-18, GAP-010 studyfrog-ui done, other crates open)

- studyfrog-ui: every top-level item documented, with its docs/src page (merged to main, 2771cecf).
- Doc entries in `scripts/source/baseline.txt`: 456 across 19 crates, led by studyfrog-service (130) and
  studyfrog-store (92). Documentation of the remaining crates is in progress (worktree branch of the GAP-010 agent).

## Progress (2026-12-18, resolved)

Resolved 2026-12-18: the baseline has no `doc` or `page` rows. Every top-level item in the workspace has a `///` comment and a docs/src page. Merged to main (commits 9951057e, 14e14a37, f2c6f3e6 and the per-crate commits from the GAP-010 branch).
