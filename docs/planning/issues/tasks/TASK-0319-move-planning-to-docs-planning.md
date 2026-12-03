---
id: TASK-0319
type: task
title: "Move planning to docs/planning with generated views"
status: done
resolution: completed
priority: high
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f820f929]
pull_requests: []
labels: [tooling, docs]
created: 2026-12-03
updated: 2026-12-03
---

# TASK-0319: Move planning to docs/planning with generated views

## Description

Convert the 732 items in `docs/issues/` to the template schema in `docs/planning/issues/`, turn the roadmap phases into milestones MS-000 to MS-022, and replace `board.sh`, `priority-list.sh` and `check-issues.sh` with `scripts/planning/planning.py`.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated (the template's `test_planning.py` runs in the gate)
- [ ] `scripts/check.sh` passes: the steps that run on Windows pass (format, repo-lint, line count, layering, no-`impl` scan, planning); clippy and tests need Linux, because `studyfrog-service` uses `std::os::unix`, and run in CI
- [x] Docs updated if behaviour changed

## Resolution

732 items converted into `docs/planning/issues/`, 23 milestones (MS-000 to MS-022) created from the roadmap
table, and the generated views written by `scripts/planning/planning.py`. Relative links in every Markdown file
were rewritten to the new paths (broken links went from 46 to 24; the rest are placeholder paths in examples).
The working copy is now LF (`.gitattributes`), which `rustfmt.toml` requires, and `scripts/check.sh` checks
formatting crate by crate, because `cargo fmt --all` exceeds the Windows command-line limit.

## Notes

Build vs buy: the template's `planning.py` (standard library only) replaces the board, issue and priority-list modules of `tools/repo-lint`. IDs keep their digits: the checker accepts three or more, because commit footers name four-digit IDs. Commits were filled from `Refs:` footers; `created` and `updated` from git history; bug `severity` defaults to `major` and open priorities to `medium` (`high` when in progress), since the old schema had neither.
