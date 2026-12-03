---
id: TASK-0077
type: task
title: "Per-stack daily budgets"
status: done
resolution: completed
priority: medium
story: STORY-0034
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [57028a51]
pull_requests: []
labels: [m3, service, rehearsal, store]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0077: Per-stack daily budgets

## Description

Anki-style daily limits.

Per-stack daily budgets.

## Definition of done

- [x] Spaced order applies each stack's remaining new/review allowance plus an optional global budget
- [x] Remaining = limit minus today's distinct new and reviewed items, from the review history
- [x] Day boundaries are injected (`DayWindow`), practice-only runs never count

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`Budgets { global, per_stack }` in rehearsal: per-stack allowances are applied in queue order (most overdue first), then the global cap. The service computes each stack's remaining allowance as limit minus today's distinct new/reviewed items (`DayWindow` injected). Tested: allowance spent within a day, practice runs do not count, next day resets, review limit.

### Dependencies

TASK-0075.
