---
id: TASK-0237
type: task
title: "Grade, store and list exam results"
status: done
resolution: completed
priority: medium
story: STORY-0127
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, service]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0237: Grade, store and list exam results

## Description

Part of STORY-0127.

`studyfrog-service/src/exam.rs`, `run_history.rs`.

## Definition of done

- [x] grade_exam reads the run's queue, answers and latest scores, computes and stores the result; the run history shows it; tested end to end on a fixture vault

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

The latest score of an item counts; items are counted once even if the queue repeats them.

### Dependencies

TASK-0236.
