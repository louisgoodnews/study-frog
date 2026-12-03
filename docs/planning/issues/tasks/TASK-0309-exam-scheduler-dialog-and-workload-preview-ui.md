---
id: TASK-0309
type: task
title: "Exam Scheduler dialog with stack/item picker, Custom vs Proposed weeks, and load preview"
status: done
resolution: completed
priority: medium
story: STORY-0248
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, ui]
estimate: 3
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0309: Exam Scheduler dialog with stack/item picker, Custom vs Proposed weeks, and load preview

## Description

Part of `STORY-0248`. Provides the interactive UI for configuring an exam, linking study material, and previewing the generated schedule.

Build the Exam Scheduler dialog/panel in `studyfrog-ui` (using redesign cards and `palette_of(ui)` tokens) wired to `studyfrog-service` for stats-based week estimation, preview generation, and persistence.

## Definition of done

- [x] Users can create or edit an exam plan, set its target date, and attach whole stacks and/or individual cards, questions, and notes
- [x] Users can toggle between Custom weeks (stepper/input) and StudyFrog proposed (N weeks) with the factor breakdown displayed
- [x] A live workload preview shows daily/weekly item counts, capacity warnings if tight, and Apply / Re-balance actions

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Split state, dialog view, and preview rendering into modular files $\le 250$ LOC (P6).

### Dependencies

- `STORY-0248`, `TASK-0306`, `TASK-0308`
