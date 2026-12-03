---
id: TASK-0070
type: task
title: "Queue filters"
status: done
resolution: completed
priority: medium
story: STORY-0033
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [04570922]
pull_requests: []
labels: [m3, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0070: Queue filters

## Description

Filters apply before ordering and the length cap.

Queue filters.

## Definition of done

- [x] Filter by kind, stack, tags (any), state (new, learned, due, not due) and difficulty range
- [x] Empty list means no restriction; difficulty filter excludes items without memory state
- [x] proptest: filtered result is a subset and respects every predicate

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Difficulty needs an FSRS memory state; SM-2 items have none and are excluded by a difficulty filter (documented).

### Dependencies

TASK-0068.
