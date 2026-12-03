---
id: TASK-0280
type: task
title: "Pure regression rule with a bootstrap interval, and its unit tests"
status: done
resolution: completed
priority: medium
story: STORY-0202
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m14, perf, tooling]
estimate: 3
created: 2026-11-22
updated: 2026-11-22
---

# TASK-0280: Pure regression rule with a bootstrap interval, and its unit tests

## Description

Part of STORY-0202. Standard library only: a bootstrap of 2000 resamples is about 40 lines, which fits better
than a statistics crate for this one comparison (P10).

`tools/repo-lint/src/bench_compare.rs` (rule, 195 lines) and `bench_compare/tests.rs` (tests, the file kept under 250 lines).

## Definition of done

- [x] The rule of EPIC-067 Decisions is implemented as pure functions
- [x] Unit tests with known outcomes pass (12 tests in repo-lint)

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

- Regression: the interval's lower end is above 1.0 and the effect is above the floor. Improvement is the mirror.
- The floor for a noisy baseline is large: a test with a baseline spreading 48% requires about 146% to flag anything.
- The interval is resampled over the runs, so with 5 runs it is coarse. `more_runs_needed` reports that.

### Dependencies

STORY-0202.

### Open Questions

- The 5% floor is provisional (EPIC-067).
