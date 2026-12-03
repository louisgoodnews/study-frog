---
id: TASK-0018
type: task
title: "SM-2 functions"
status: done
resolution: completed
priority: medium
story: STORY-0008
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [92c372bc]
pull_requests: []
labels: [m1, srs]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0018: SM-2 functions

## Description

Baseline algorithm.

SM-2 functions.

## Definition of done

- [x] SM-2 next state and interval as pure functions
- [x] proptests for bounds

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Source: super-memory.com SM-2 page (verified 2026-10-30). Grade mapping Again=1, Hard=3, Good=4, Easy=5 is ours; intervals round up per the original. `Sm2State` lives in core. SM-2 tests are hand-computed from the original rules, not reference-implementation vectors.

### Dependencies

TASK-0014.
