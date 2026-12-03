---
id: TASK-0017
type: task
title: "FSRS property and golden tests"
status: done
resolution: completed
priority: medium
story: STORY-0007
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e80a6f4a]
pull_requests: []
labels: [m1, srs]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0017: FSRS property and golden tests

## Description

Verification for TASK-0016.

FSRS property and golden tests.

## Definition of done

- [x] Golden vectors from the reference implementation
- [x] proptests: interval monotonic in rating, stability non-negative, retrievability in [0,1] and decreasing

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Golden source: py-fsrs `tests/test_basic.py::test_review_card` (intervals `[0,2,11,46,163,498,0,0,2,4,7,12,21]`). The harness emulates learning steps (1m, 10m) as plain data. Reference code was not executed: running the external package was blocked by the sandbox policy, so expected values come from the reference test file.

### Dependencies

TASK-0016.
