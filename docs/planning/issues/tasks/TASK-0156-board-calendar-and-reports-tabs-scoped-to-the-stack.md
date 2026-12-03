---
id: TASK-0156
type: task
title: "Board, Calendar and Reports tabs scoped to the stack"
status: done
resolution: completed
priority: medium
story: STORY-0064
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a74d474b]
pull_requests: []
labels: [m10, ui, board, calendar, report]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0156: Board, Calendar and Reports tabs scoped to the stack

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add a stack scope to the existing views.

## Definition of done

- [x] Board, Calendar and Reports show only the stack's data and share their code with the global screens
- [x] The board groups by status when statuses exist

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

STORY-0063, STORY-0061 and STORY-0062.
