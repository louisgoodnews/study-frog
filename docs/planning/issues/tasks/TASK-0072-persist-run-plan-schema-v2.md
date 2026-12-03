---
id: TASK-0072
type: task
title: "Persist run plan (schema v2)"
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
commits: [1bd66a45]
pull_requests: []
labels: [m3, store]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0072: Persist run plan (schema v2)

## Description

Demonstrates the first real schema upgrade.

Persist run plan (schema v2).

## Definition of done

- [x] Migration v2 adds order, effect, seed, limit and requeue flag to `run`
- [x] Upgrades a v1 database in place
- [x] Filter is not persisted (the queue itself is)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Migration v2 adds `order_name`, `effect`, `seed`, `run_limit`, `requeue_again` (with CHECK constraints; `order` is a reserved word, hence `order_name`). Defaults equal the spaced plan. Tested: a v1 database with a run row upgrades in place. The filter is not stored; `load_run` returns an empty filter.

### Dependencies

TASK-0068.
