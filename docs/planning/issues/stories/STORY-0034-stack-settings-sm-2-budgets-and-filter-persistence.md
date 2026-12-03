---
id: STORY-0034
type: story
title: "Stack settings, SM-2, budgets and filter persistence"
status: done
resolution: completed
priority: medium
epic: EPIC-018
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m3, service, store, md, core]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0034: Stack settings, SM-2, budgets and filter persistence

## User story

Four tasks, ordered by dependency.

## Acceptance criteria

- [x] `scheduler` (fsrs|sm2), `request_retention` and daily limits of a stack are parsed, indexed and used
- [x] Ratings go through the stack's scheduler; reviews are shared history
- [x] Spaced runs honour per-stack daily limits using today's review counts
- [x] The run filter round-trips through the database

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Owner request: take on the service gaps before M4.

### Design Notes

Children: TASK-0074, TASK-0075, TASK-0076, TASK-0077. Parent epic EPIC-018.

### Dependencies

M3 exit.
