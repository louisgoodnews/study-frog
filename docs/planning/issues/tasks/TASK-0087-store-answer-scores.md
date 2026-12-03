---
id: TASK-0087
type: task
title: "Store answer scores with the run"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [502e0b13]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0087: Store answer scores with the run

## Description

An open flag from STATUS.md.

Store answer scores with the run.

## Definition of done

- [x] Schema v6 answer_score
- [x] The comparison is stored when it finishes; the review shows the match per item

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`store::answer_scores`, `service::compare::record_answer_score`. A failed save is noted next to the engine name, not hidden.
