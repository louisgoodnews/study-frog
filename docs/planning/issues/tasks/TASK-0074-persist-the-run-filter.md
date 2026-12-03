---
id: TASK-0074
type: task
title: "Persist the run filter"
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
labels: [m3, store]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0074: Persist the run filter

## Description

The plan must be reproducible from the database.

Persist the run filter.

## Definition of done

- [x] Migration v3 stores the filter (kinds, stacks, tags, state, difficulty range)
- [x] `load_run` returns the exact plan that was stored
- [x] Persisted names for kind and state filters live in core

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Migration v3: `filter_state`, `filter_diff_min/max` on `run`, ordered list tables for kinds, stacks and tags (a position column keeps order; tags may contain any character). Tested with a full filter (order, non-ASCII, commas, tabs).

### Dependencies

TASK-0072.
