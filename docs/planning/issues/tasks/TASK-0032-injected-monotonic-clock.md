---
id: TASK-0032
type: task
title: "Injected monotonic clock"
status: done
resolution: completed
priority: medium
story: STORY-0014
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

# TASK-0032: Injected monotonic clock

## Description

Spec: latency capture.

Injected monotonic clock.

## Definition of done

- [x] `Clock` trait (the one permitted seam) with a system implementation and a fake
- [x] Latency = event time - ItemShown - paused time within the item
- [x] Pause/resume property tests

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`Clock` trait (system and manual implementations; `input_now` stamps an action). Latency = t - shown_at - paused time within the item; tested with several pauses, a pause before rating, and no leakage into the next item. Time going backwards is refused.

### Dependencies

TASK-0031.
