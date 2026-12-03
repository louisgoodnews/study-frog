---
id: TASK-0035
type: task
title: "Rehearsal benchmark"
status: done
resolution: completed
priority: medium
story: STORY-0015
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [04570922]
pull_requests: []
labels: [m3, rehearsal, perf]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0035: Rehearsal benchmark

## Description

Replaces the provisional budget with a measurement.

Rehearsal benchmark.

## Definition of done

- [x] criterion: step transition < 10 us (budget), queue build for 10k due items
- [x] Baseline recorded in BENCHMARKING.md; zero allocation per step where practical

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

criterion bench in `crates/studyfrog-rehearsal/benches/rehearsal.rs`. Allocation counting is not done: a counting global allocator needs `unsafe` (forbidden workspace-wide); `dhat` would be the route if a profile ever shows allocator pressure. Measured: 23 ns per step; queue build for 10k candidates: spaced 337 us, shuffled 82 us, hardest-first 1.08 ms, lowest-retrievability 3.9 ms (a `powf` per comparison; cache keys if it ever matters).

### Dependencies

TASK-0031, TASK-0034.
