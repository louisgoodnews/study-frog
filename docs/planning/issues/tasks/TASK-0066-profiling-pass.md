---
id: TASK-0066
type: task
title: "Profiling pass"
status: done
resolution: completed
priority: medium
story: STORY-0032
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [97fb109b]
pull_requests: []
labels: [m8, bench]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0066: Profiling pass

## Description

Profiling pass.

## Definition of done

- [x] Every benchmark of the workspace run and compared with its budget
- [x] The one hot spot found is fixed and re-measured

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Result in docs/contributing/BENCHMARKING.md. The lowest-recall queue computed a `powf` per comparison: computing it once per item took 10k items from 3.39 ms to 0.47 ms. `perf` is not installed on the reference machine, so the pass used the benchmarks and reasoning about the comparator rather than a sampling profile.
