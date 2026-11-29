---
id: TASK-0286
type: task
title: "Profile the slowest screen and record the profile"
status: backlog
epic: EPIC-067
parents: ['STORY-0205']
estimate: 1
labels: [m14, perf]
acceptance_criteria:
  - 'The slowest screen from STORY-0204 has a profile (perf or cargo flamegraph) recorded in this task, naming its hot functions'
  - 'Any change made for it shows before and after numbers in its commit message (P7)'
---

## Context
Part of STORY-0205. EPIC-067 asks for a profile of the slowest screen.

## Description
Profile on the owner's machine. `perf` is not installed in this container, so no profile is recorded here.

## Acceptance Criteria
- [ ] A profile is recorded here, naming the hot functions
- [ ] Changes show before and after numbers in their commit

## Attempt (2026-11-24)
- `perf` is not installed on the reference machine (`which perf` is empty). No system package was installed.
  The task stays in `backlog`.

## Attempt (2026-11-29)
- `STORY-0204` is now `done` and identified `rehearse` as the slowest interactive screen by median frame time (1.83–2.24 ms median on `homebox-ref`, `docs/benchmarks/frame-time-1.4.0/`).
- Re-checked profiler availability on `homebox-ref`: `which perf` is still missing, `cargo flamegraph --help` is unavailable, and `/proc/sys/kernel/perf_event_paranoid` is `2`. Remains blocked in `backlog` until `perf` or `cargo-flamegraph` is installed by the owner.

## Design Notes
- Profile before optimising (BENCHMARKING.md).

## Dependencies
STORY-0204 (which screen is slowest); a profiler on the owner's machine.

## Open Questions
None.
