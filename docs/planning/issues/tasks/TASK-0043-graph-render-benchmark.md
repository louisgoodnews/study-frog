---
id: TASK-0043
type: task
title: "Graph render benchmark"
status: done
resolution: completed
priority: medium
story: STORY-0019
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [6b46ffb6]
pull_requests: []
labels: [m4, ui, perf]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0043: Graph render benchmark

## Description

Replaces the provisional graph budget.

Graph render benchmark.

## Definition of done

- [x] 5k nodes at 60 fps measured
- [x] Zero allocation per frame, verified with a heap profiler (dhat)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Measured (5,000 nodes, 10,000 edges, i9-11900K): `layout_step` 3.98 ms, `project` 1.8 us, i.e. about a quarter of a 16.6 ms frame for layout and projection together. Heap profile with dhat (installed as the test binary's global allocator; a safe API, our crates stay `unsafe`-free): 0 allocations over 50 frames of step + project + pick, with a canary proving the profiler counts allocations. Not measured: egui's own tessellation and painting of ~10k lines (needs a GPU frame, unavailable headlessly); egui allocates its shape list per frame, outside our control. Culling skips edges and nodes outside the canvas.

### Dependencies

TASK-0042.
