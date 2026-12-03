---
id: TASK-0061
type: task
title: "Review-load forecast and backtest"
status: done
resolution: completed
priority: medium
story: STORY-0029
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d9b41033]
pull_requests: []
labels: [m7, report]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0061: Review-load forecast and backtest

## Description

The exit criterion asks for a measured forecast error.

Review-load forecast and backtest.

## Definition of done

- [x] Expected reviews per day projected from schedule, growth, lapses and the new-item pace
- [x] The model is estimated from the history
- [x] Backtest compares a forecast with what happened (weekly error, bias); a seeded simulated learner supplies history when the real one is short

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`report::forecast`, `backtest`, `simulate`. Measured on simulated histories: weekly totals off by 9 to 11 %, forecast 8 to 11 % low. Not yet measured on a real history, because none exists yet.

### Dependencies

TASK-0059.
