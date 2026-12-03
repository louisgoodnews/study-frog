---
id: MS-006
type: milestone
title: "M6 SLM comparison and rehearsal insights"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-006: M6 SLM comparison and rehearsal insights

Epics join this milestone by setting `milestone: MS-006` in their own frontmatter.

## Goal

Local SLM scoring of free-text answers.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M6-slm-comparison.md)

**Goal:** Local SLM scoring of free-text answers.

**Entry criteria:** M4 exit met (M5 not required); ADR 0004 spike run.

### Epics, stories, tasks

- **EPIC-012** SLM runtime
  - **STORY-0023** Runtime trait and implementation
    - TASK-0049 SlmRuntime trait
    - TASK-0050 candle embedder and spike
    - TASK-0051 Model management
- **EPIC-013** Comparison scoring
  - **STORY-0024** Scoring contract
    - TASK-0052 Score functions
    - TASK-0053 Scoring property tests
  - **STORY-0025** UI integration
    - TASK-0054 Answer input in rehearsal
    - TASK-0055 SLM benchmark

- **EPIC-019** Rehearsal insights (added during M6)
  - **STORY-0035** Marks, reading speed and the post-run review
    - TASK-0081 Difficulty marks during a run
    - TASK-0082 Reading-speed rating suggestion
    - TASK-0083 Post-run review and applying a suggestion
    - TASK-0084 Reading-speed test
    - TASK-0085 Slow reads suggest difficulty
    - TASK-0086 to TASK-0090 Follow-ups from the open flags (calibration, stored answer scores, word-matching setting, mark suggestions, reading thresholds)
    - TASK-0091 Shuffling is a switch of its own
    - TASK-0092 Native folder dialog

### Exit criteria

- [x] ADR 0004 Accepted with measured numbers
- [x] User types an answer and receives a score and verdict offline
- [x] Scoring proptests pass; p95 latency within budget (lexical runtime: about 21 µs)
- [x] Runtime swappable behind `SlmRuntime` (second impl or test double proves it)

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
