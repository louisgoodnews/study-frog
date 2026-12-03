---
id: MS-007
type: milestone
title: "M7 Achievements and reporting"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-007: M7 Achievements and reporting

Epics join this milestone by setting `milestone: MS-007` in their own frontmatter.

## Goal

Motivation and insight.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M7-achievements-and-reporting.md)

**Goal:** Motivation and insight.

**Entry criteria:** M3 and M4 exit met.

### Epics, stories, tasks

- **EPIC-014** Achievements
  - **STORY-0026** Rule engine
    - TASK-0056 Rule data model
    - TASK-0057 Evaluator
  - **STORY-0027** Achievement UI
    - TASK-0058 Achievements screen and announcements
- **EPIC-015** Reporting and forecasting
  - **STORY-0028** Retention and latency reports
    - TASK-0059 Retention curves
    - TASK-0060 Latency distributions
  - **STORY-0029** Forecasting
    - TASK-0061 Review-load forecast
    - TASK-0062 Report screens

### Exit criteria

- [x] Stack and global achievements unlock from review history
- [x] Retention curve, latency distribution and review-load forecast are shown
- [x] Forecast backtest error reported on real or simulated history
- [x] Reports compute within budget on 100k reviews

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
