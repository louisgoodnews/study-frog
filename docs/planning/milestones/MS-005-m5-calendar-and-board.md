---
id: MS-005
type: milestone
title: "M5 Calendar and board"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-005: M5 Calendar and board

Epics join this milestone by setting `milestone: MS-005` in their own frontmatter.

## Goal

Planning and task management.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M5-calendar-and-board.md)

**Goal:** Planning and task management.

**Entry criteria:** M4 exit met.

### Epics, stories, tasks

- **EPIC-010** Calendar and planning
  - **STORY-0020** Session planning
    - TASK-0044 Session model and recurrence
    - TASK-0078 Local time zone and local-day windows
    - TASK-0079 Persist sessions
    - TASK-0045 Calendar view
- **EPIC-011** Scrum/kanban board
  - **STORY-0021** Board model
    - TASK-0046 Columns and WIP limits
    - TASK-0047 Move and push semantics
    - TASK-0080 Persist the board
  - **STORY-0022** Board UI
    - TASK-0048 Board view with drag and drop

### Exit criteria

- [x] Sessions can be scheduled, linked to stacks, and recur
- [x] Board enforces WIP limits (property-tested)
- [x] Drag and push semantics work in the UI
- [x] Calendar and board persist across restarts

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
