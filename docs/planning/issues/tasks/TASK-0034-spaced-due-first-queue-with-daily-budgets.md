---
id: TASK-0034
type: task
title: "Spaced (due-first) queue with daily budgets"
status: done
resolution: completed
priority: medium
story: STORY-0015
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

# TASK-0034: Spaced (due-first) queue with daily budgets

## Description

Inputs: due list and new list as plain data.

Spaced (due-first) queue with daily budgets.

## Definition of done

- [x] Spaced order: due items first (most overdue first), then new items; daily new and review budgets are inputs
- [x] Deterministic given a seed for any shuffling
- [x] proptest: respects limits, no duplicates

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

SoA vs AoS decision for the event log is taken here with data (EPIC-003 open question).

### Dependencies

TASK-0033.
