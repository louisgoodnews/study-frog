---
id: TASK-0014
type: task
title: "Review and Rating types"
status: done
resolution: completed
priority: medium
story: STORY-0006
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [9c29eb73]
pull_requests: []
labels: [m1, core, srs]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0014: Review and Rating types

## Description

Input for srs.

Review and Rating types.

## Definition of done

- [x] Rating enum Again/Hard/Good/Easy
- [x] Review record: item uid, rating, timestamp, elapsed days

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Data only. `Rating` has explicit discriminants 1..4 (the persisted values) with free functions `rating_value` / `rating_from_value`. `Review.elapsed_days` is `f32` days since the previous review (0 for the first). FSRS memory state (`MemState`) is not here; it arrives with TASK-0016.

### Dependencies

TASK-0012.

### Open Questions

Resolved in TASK-0013: use `UnixMs(i64)` from `studyfrog-core::time`; no chrono/time in core.
