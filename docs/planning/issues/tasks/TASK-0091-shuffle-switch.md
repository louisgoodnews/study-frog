---
id: TASK-0091
type: task
title: "Shuffling is a switch of its own"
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
commits: [1a7f9065]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0091: Shuffling is a switch of its own

## Description

A decision from the owner review.

Shuffling is a switch of its own.

## Definition of done

- [x] Any order can be shuffled; the effect on the schedule does not change
- [x] A limit cuts by priority and the cut items are shuffled; a sequential run samples at random
- [x] Stored shuffled runs are converted (schema v7)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`RunPlan.shuffle`; `Order::Shuffled` is gone. The Rehearse screen has a "Shuffle the order of the chosen items" checkbox.
