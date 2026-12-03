---
id: MS-001
type: milestone
title: "M1 Core domain"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-001: M1 Core domain

Epics join this milestone by setting `milestone: MS-001` in their own frontmatter.

## Goal

Pure data types and the scheduling algorithm.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M1-core-domain.md)

**Goal:** Pure data types and the scheduling algorithm.

**Entry criteria:** M0 exit met.

### Epics, stories, tasks

- **EPIC-003** Core domain types
  - **STORY-0005** Identity and content types
    - TASK-0012 Id newtypes and arena indices
    - TASK-0013 Stack, Note, Card, Question structs
  - **STORY-0006** Review and run data
    - TASK-0014 Review and Rating types
    - TASK-0015 Run and event types
- **EPIC-004** SRS scheduling
  - **STORY-0007** FSRS implementation
    - TASK-0016 FSRS pure functions
    - TASK-0017 FSRS property and golden tests
  - **STORY-0008** SM-2 baseline
    - TASK-0018 SM-2 functions
    - TASK-0019 SRS criterion benchmark

### Exit criteria

- [x] `studyfrog-core` defines ids, Stack, Note, Card, Question, Review, Run and event types, data only
- [x] FSRS and SM-2 pass proptests and golden vectors (FSRS: py-fsrs reference intervals; SM-2: hand-computed from the original rules)
- [x] `cargo bench -p studyfrog-srs` baseline recorded
- [x] No `impl` behaviour blocks (scan passes)

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
