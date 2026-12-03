---
id: TASK-0321
type: task
title: "Per-item source docs and the 150-line limit"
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
commits: [49824416]
pull_requests: []
labels: [tooling, docs]
created: 2026-12-03
updated: 2026-12-03
---

# TASK-0321: Per-item source docs and the 150-line limit

## Description

Add `scripts/source/check_source.py` to the gate, generate a `docs/src/` page for every top-level item from its `///` comment, and lower the file limit from 250 to 150 lines with a shrinking baseline for files that are over it today.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated (`scripts/source/test_baseline.py`)
- [ ] `scripts/check.sh` passes: the steps that run on Windows pass; clippy and tests need Linux (GAP-012)
- [x] Docs updated if behaviour changed

## Resolution

`scripts/source/check_source.py` runs in the gate at 150 lines, with `scripts/source/baseline.txt` listing the
problems that existed on adoption (DEC-0022): 718 oversized files and 2,534 undocumented items. `pages.py` wrote
5,972 pages under `docs/src/` from existing `///` comments. `scripts/linecount.sh` is removed. GAP-009, GAP-010
and GAP-011 track the remaining work.

## Notes

Build vs buy: the template's checker is kept (standard library, 115 lines); the baseline is a separate module so
the checker stays as the template has it apart from three lines.

