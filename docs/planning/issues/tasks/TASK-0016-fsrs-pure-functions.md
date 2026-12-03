---
id: TASK-0016
type: task
title: "FSRS pure functions"
status: done
resolution: completed
priority: medium
story: STORY-0007
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e80a6f4a]
pull_requests: []
labels: [m1, srs]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0016: FSRS pure functions

## Description

Spec pins FSRS-6.

FSRS pure functions.

## Definition of done

- [x] next_state, interval_days, retrievability per spec (FSRS-6, 21 weights)
- [x] No clock or RNG inside; fuzz seed is an argument

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Equations follow the FSRS-6 wiki and the py-fsrs scheduler (cross-checked: the golden test reproduces its intervals). `MemState` lives in `core` because the store persists it. Elapsed days are whole days; `< 1` selects the short-term path. f32 throughout. Weights are not range-validated yet (optimiser work, post-M7).

### Dependencies

TASK-0014.
