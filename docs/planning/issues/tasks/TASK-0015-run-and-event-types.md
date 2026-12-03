---
id: TASK-0015
type: task
title: "Run and event types"
status: done
resolution: completed
priority: medium
story: STORY-0006
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e39244b7]
pull_requests: []
labels: [m1, core, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0015: Run and event types

## Description

Rehearsal engine input and output.

Run and event types.

## Definition of done

- [x] Run, RunEvent variants per docs/specs/rehearsal-run.md
- [x] Latency in integer ms

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Data only. Events are AoS (`RunEvent` with `EventKind` enum); SoA deferred to the M3 benchmark. `t_ms`/latency are `u32` ms. Persisted names via free functions (`event_name`, `run_state_name`, ...).

### Dependencies

TASK-0012.

### Open Questions

SoA vs AoS for the event log: decide with the TASK-0035 benchmark.
