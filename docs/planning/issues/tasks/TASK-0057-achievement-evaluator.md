---
id: TASK-0057
type: task
title: "Evaluator and unlock memory"
status: done
resolution: completed
priority: medium
story: STORY-0026
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a637a6a1]
pull_requests: []
labels: [m7, achieve, store, service]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0057: Evaluator and unlock memory

## Description

Evaluation must be repeatable.

Evaluator and unlock memory.

## Definition of done

- [x] Statistics per vault and per stack from the review history; the streak follows the local day
- [x] Each rule unlocks once and keeps its first time (schema v5 `achievement_unlock`)
- [x] Stacks with no history still show their goals

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`achieve::stats` and `achieve::evaluate` are pure and property-tested; `service::achievements` reads the history and stores new unlocks; checking twice unlocks nothing new.

### Dependencies

TASK-0056.
