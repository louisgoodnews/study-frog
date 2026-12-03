---
id: TASK-0321
type: task
title: "Per-item source docs and the 150-line limit"
status: backlog
resolution: null
priority: high
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [tooling, docs]
created: 2026-12-03
updated: 2026-12-03
---

# TASK-0321: Per-item source docs and the 150-line limit

## Description

Add `scripts/source/check_source.py` to the gate, generate a `docs/src/` page for every top-level item from its `///` comment, and lower the file limit from 250 to 150 lines with a shrinking baseline for files that are over it today.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated
- [ ] `scripts/check.sh` passes
- [ ] Docs updated if behaviour changed

## Resolution

Open.

## Notes


