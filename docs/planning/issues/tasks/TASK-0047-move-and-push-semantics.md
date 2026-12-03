---
id: TASK-0047
type: task
title: "Move and push semantics"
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
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0047: Move and push semantics

## Description

The pull-system rule of kanban.

Move and push semantics.

## Definition of done

- [x] `move_card` to a column and position; Strict refuses a move that would exceed a limit, Force allows it
- [x] Reordering inside a column is always allowed
- [x] `push` moves a card one column forward, `pull` one back, to the top of the target
- [x] Property tests: cards are conserved and no limit is exceeded by Strict moves from a valid board

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`moves`: `move_card`, `push`, `pull`, `shift`; `ops::BoardOp` + `apply` as the command form. Strict refuses entering a full column, Force allows it and the column shows as over limit; reordering inside a column is always allowed. Property tests: 80-operation random sequences keep ids unique, card count exact and never exceed a limit in Strict mode; move then reverse restores the board exactly.

### Dependencies

TASK-0046.
