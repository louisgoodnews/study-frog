---
id: STORY-0205
type: story
title: "Allocations in the render loops, counted with dhat, and a profile of the slowest screen"
status: done
resolution: completed
priority: medium
epic: EPIC-067
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [5624face]
pull_requests: []
labels: [m14, perf, tooling]
estimate: 3
created: 2026-11-22
updated: 2026-12-01
---

# STORY-0205: Allocations in the render loops, counted with dhat, and a profile of the slowest screen

## User story

- `dhat` is already a workspace dependency (used by the graph test), so no new crate is needed.
- Each further render loop gets a test, one per test binary, because dhat allows one profiler per process.
- The slowest screen gets a profile (`perf` or `cargo flamegraph`), which is not installed in this container.

## Acceptance criteria

- [x] Each render loop of the interactive screens has a dhat test or a recorded allocation count per frame (TASK-0285; verified `alloc_console` 881.4/frame, `alloc_rehearsal_card` 946.1/frame, `alloc_reports` 1294.4/frame under `RUST_MIN_STACK=16777216`)
- [x] The graph layout, projection and picking loop asserts zero allocations over 50 frames (existing: crates/studyfrog-graph/tests/allocs.rs)
- [x] The slowest screen has a profile recorded in its task (TASK-0286)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

P7: no allocation in render loops, and profile before optimising. BENCHMARKING.md says a counting allocator needs
`unsafe`, which is forbidden, so allocations are counted with `dhat`.

### Design Notes

- The existing graph test is the pattern: a canary allocation proves the profiler counts, then the loop must add zero.
- A loop that allocates is not fixed in this story; it becomes a task with its own budget and before/after numbers.

### Dependencies

TASK-0285, TASK-0286. TASK-0286 needs the slowest screen from STORY-0204.

### Open Questions

- Which render loops allocate on each frame today. Not measured yet.
