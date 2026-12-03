---
id: MS-003
type: milestone
title: "M3 Rehearsal engine"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-003: M3 Rehearsal engine

Epics join this milestone by setting `milestone: MS-003` in their own frontmatter.

## Goal

Headless rehearsal runs with latency capture and SRS updates.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M3-rehearsal-engine.md)

**Goal:** Headless rehearsal runs with latency capture and SRS updates.

**Entry criteria:** M2 exit met.

### Epics, stories, tasks

- **EPIC-007** Rehearsal engine
  - **STORY-0013** Run state machine
    - TASK-0030 Run input types and transition errors
    - TASK-0031 Transition functions
    - TASK-0071 Requeue on Again and schedule effect
  - **STORY-0014** Latency capture
    - TASK-0032 Injected monotonic clock
    - TASK-0033 Persist run events
  - **STORY-0015** Queue selection
    - TASK-0034 Spaced (due-first) queue with daily budgets
    - TASK-0035 Rehearsal benchmark
  - **STORY-0033** Run plans, orders and filters
    - TASK-0068 Run plan types in core
    - TASK-0069 Practice orders
    - TASK-0070 Queue filters
    - TASK-0072 Persist run plan (schema v2)
- **EPIC-018** Service layer completion (M3 follow-up)
  - **STORY-0034** Stack settings, SM-2, budgets and filter persistence
    - TASK-0074 Persist the run filter
    - TASK-0075 Stack settings in the index
    - TASK-0076 SM-2 in the service
    - TASK-0077 Per-stack daily budgets

### Exit criteria

- [x] A scripted run (test harness) produces the expected event log
- [x] Latency excludes paused time (tested)
- [x] Run results update SRS state and persist
- [x] Crash recovery marks runs aborted
- [x] Rehearsal step bench under budget
- [x] Runs can be built with any order (due-first, sequential, shuffled, hardest/easiest, stalest, lowest recall) and filters; a practice-only run leaves the schedule untouched

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
