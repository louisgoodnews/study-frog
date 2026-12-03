---
id: TASK-0046
type: task
title: "Columns and WIP limits"
status: done
resolution: completed
priority: medium
story: STORY-0021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a837d4d1]
pull_requests: []
labels: [m5, board]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0046: Columns and WIP limits

## Description

Kanban: limit work in progress.

Columns and WIP limits.

## Definition of done

- [x] `Board`, `Column` (name, optional WIP limit), `Card` as plain data
- [x] Default board: Backlog, Doing (limit 3), Review, Done
- [x] Adding, renaming, reordering and removing columns keeps every card
- [x] Invariants: unique ids, every card in exactly one column

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-board::model` (Board, Column, Card, default board Backlog/Doing(3)/Review/Done) and `edit` (add/update/remove card, add/edit/remove/move column). Removing a column hands its cards to the previous column (the next if it was first), which may leave that column over its limit; lowering a limit below the count flags the column and moves nothing.

### Open Questions

What happens to cards when their column is removed? Decision: they move to the previous column (or next if first).
