---
id: TASK-0071
type: task
title: "Requeue on Again and schedule effect"
status: done
resolution: completed
priority: medium
story: STORY-0013
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [332e4e2f]
pull_requests: []
labels: [m3, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0071: Requeue on Again and schedule effect

## Description

Practice runs must not disturb the schedule; spaced runs behave like learning steps.

Requeue on Again and schedule effect.

## Definition of done

- [x] With `requeue_again`, an item rated Again returns to the end of the queue (at most 3 times per item per run)
- [x] Events carry enough for the shell to apply the schedule only when the plan's effect is UpdateSchedule
- [x] Skipped items are not requeued

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Requeue in `step.rs`: Again with `requeue_again` pushes the item to the end, at most `MAX_REQUEUES` (3) per item per run; skips and non-requeue plans never requeue. Applying the schedule effect is left to the shell, which reads `plan.effect` (wired in TASK-0033).

### Dependencies

TASK-0031.
