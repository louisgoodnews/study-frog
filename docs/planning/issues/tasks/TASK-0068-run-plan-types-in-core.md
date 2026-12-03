---
id: TASK-0068
type: task
title: "Run plan types in core"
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
commits: [332e4e2f]
pull_requests: []
labels: [m3, core]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0068: Run plan types in core

## Description

Plans are persisted with runs, so they belong in core.

Run plan types in core.

## Definition of done

- [x] `RunPlan { order, filter, effect, seed, limit, requeue_again }` and its parts are plain data in core
- [x] Constructors for the standard plans: spaced, sequential, shuffled, hardest, stalest
- [x] Persisted names round-trip; `Run` carries its plan

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Data plus free functions only. `ItemKind` lives in core (md has its own `Kind` that includes stacks). Defaults: spaced = Due/UpdateSchedule/requeue; sequential, shuffled, stalest = PracticeOnly/no requeue; hardest = PracticeOnly/requeue. `MAX_REQUEUES` = 3. `Run` now carries its `plan`.

### Dependencies

TASK-0015.
