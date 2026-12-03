---
id: TASK-0318
type: task
title: "Epics do not count against the WIP limit"
status: done
resolution: completed
priority: medium
story: STORY-0002
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [47f5ba85, 88832219, 9c2b2251, 156064bd]
pull_requests: []
labels: [m14, docs, tooling]
estimate: 1
created: 2026-11-30
updated: 2026-11-30
---

# TASK-0318: Epics do not count against the WIP limit

## Description

The owner asked that epics stop counting against the work-in-progress limit, because an epic seldom holds the specific task being done. Until now the limit counted epics too.

Change the WIP count in the board generator and update the rule in the issue README.

## Definition of done

- [x] `tools/repo-lint` counts only stories, tasks, subtasks and bugs toward the WIP limit of 3
- [x] `docs/issues/README.md` states the rule as it is enforced
- [x] BOARD.md is regenerated, and `scripts/board.sh --check` passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- The limit itself stays at 3.
