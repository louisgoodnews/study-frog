---
id: TASK-0069
type: task
title: "Practice orders"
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
commits: [04570922]
pull_requests: []
labels: [m3, rehearsal]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0069: Practice orders

## Description

Orders other than due-first never hide items: a run goes through the whole filtered list until it is exhausted.

Practice orders.

## Definition of done

- [x] Sequential (library order), shuffled (seeded, reproducible), hardest/easiest first, stalest first, lowest predicted recall
- [x] Deterministic: same input and seed give the same queue; every candidate appears once
- [x] proptest: result is a permutation of the filtered input

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

In-house SplitMix64 + Fisher-Yates (no rand crate, P10). Lowest-recall order uses srs::retrievability.

### Dependencies

TASK-0068.
