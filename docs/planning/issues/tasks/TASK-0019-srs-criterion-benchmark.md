---
id: TASK-0019
type: task
title: "SRS criterion benchmark"
status: done
resolution: completed
priority: medium
story: STORY-0008
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [92c372bc]
pull_requests: []
labels: [m1, srs, perf]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0019: SRS criterion benchmark

## Description

Replaces the provisional 50 ms budget with a measurement.

SRS criterion benchmark.

## Definition of done

- [x] Bench: schedule 100k cards for FSRS and SM-2
- [x] Baseline saved; budget in BENCHMARKING.md updated

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

criterion 0.8 in `crates/studyfrog-srs/benches/scheduling.rs`, deterministic LCG data, no rand dependency. Baseline `m1` saved locally (`--save-baseline m1`, lives in target/, not committed); numbers recorded in docs/contributing/BENCHMARKING.md.

### Dependencies

TASK-0016, TASK-0018.
