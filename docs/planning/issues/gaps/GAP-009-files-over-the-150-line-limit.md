---
id: GAP-009
type: gap
title: "699 source files are over the 150-line limit"
status: open
resolution: null
priority: medium
area: code
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0321]
duplicate_of: null
references: [docs/rules/principles.md, DEC-0022]
commits: []
pull_requests: []
labels: [tooling]
created: 2026-12-03
updated: 2026-12-06
---

# GAP-009: 699 source files are over the 150-line limit

## Current state

699 tracked `.rs` files are longer than 150 lines (the largest is 272 lines, `crates/studyfrog-ui/src/library_bulk.rs`), counted with `git ls-files '*.rs'` at 2026-12-05. `scripts/source/baseline.txt` has 713 `lines` entries, which lets the listed files not grow. Of those entries, 15 are stale (the file is now at or under 150 lines) and `crates/studyfrog-ui/src/pdf_ui/ink/apply.rs` (155 lines) is over the limit with no entry.

## Desired state

Every `.rs` file has at most 150 lines (principle 9) and the `lines` entries are gone. Split a file into a module directory when it has more than one purpose.

## Impact

Long files are harder to review and to keep single-purpose. Until each is split, any change to it must not add lines.

## Resolution

Open.

## Progress (2026-12-05)

The regressions in DEC-0029 are cleared: the over-limit files are split under their ceilings, the stale
baseline entries are removed, and the source check passes (2158 files). The burn-down of the remaining
exempt baseline entries stays open under DEC-0028.

## Progress (2026-12-06, DEC-0028 burn-down, crate `repo-lint`)

Per-crate pass under DEC-0028 option C. `repo-lint` (tools/repo-lint, a standalone crate outside the
workspace) was the smallest crate with baseline entries: one `lines` entry, for `bench_compare.rs` (195
lines). The file is split into a root (`bench_compare.rs`, 30 lines) and `bench_compare/` modules
`bootstrap.rs`, `compare.rs`, `input.rs`, `report.rs`, `stats.rs` and `verdict.rs` (20 to 45 lines each).
The public paths `run`, `format_line` and `Verdict` are kept. The `lines` entry and its 16 doc and page
entries are removed. Repo-lint fmt, tests (12) and clippy with `-D warnings` pass, and the source check
passes.

Over-limit files remaining: 0 in `repo-lint`, 362 in `studyfrog-ui` (last, per DEC-0028), and 695 in the
whole tree (695 `lines` entries, so every remaining over-limit file is still recorded).

## Progress (2026-12-06, DEC-0028 burn-down, crates `studyfrog-board`, `studyfrog-candle`, `studyfrog-slm`, `studyfrog-srs`, `examples/studyfrog-ext-example`)

In progress, one commit per crate, smallest first, in this order: `studyfrog-board` (2 `lines` entries:
`model.rs`, `tests/board.rs`), `studyfrog-candle` (`tests/common/mod.rs`, `tests/minilm.rs`),
`studyfrog-slm` (`src/score.rs`, `tests/score.rs`), `studyfrog-srs` (`src/optimizer.rs`,
`tests/priority_slice.rs`), `examples/studyfrog-ext-example` (`src/delimited.rs`, `tests/example.rs`).
GAP-009 stays open until `studyfrog-ui` is done as well.
