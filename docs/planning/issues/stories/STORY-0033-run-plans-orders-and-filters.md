---
id: STORY-0033
type: story
title: "Run plans, orders and filters"
status: done
resolution: completed
priority: medium
epic: EPIC-007
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m3, core, rehearsal]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0033: Run plans, orders and filters

## User story

Run plan types in core, queue builders in rehearsal, persistence in store.

## Acceptance criteria

- [x] A run is built from a plan: order, filter, limit, requeue, schedule effect
- [x] Orders: due-first, sequential, shuffled (seeded), hardest/easiest first, stalest first, lowest predicted recall
- [x] Filters: kind, stack, tags, state (new/learned/due/not due), difficulty range
- [x] The plan is persisted with the run

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Rehearsal is not only spaced repetition: users also run through every item once, shuffle, or drill the hard ones (owner requirement, 2026-10-30).

### Design Notes

Children: TASK-0068, TASK-0069, TASK-0070, TASK-0072. Parent epic EPIC-007.

### Dependencies

Needs TASK-0015 (run types) and the SRS functions.
