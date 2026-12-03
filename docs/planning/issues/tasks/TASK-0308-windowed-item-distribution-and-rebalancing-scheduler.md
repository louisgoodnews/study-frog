---
id: TASK-0308
type: task
title: "Windowed item distribution and re-balancing scheduler in studyfrog-calendar"
status: done
resolution: completed
priority: medium
story: STORY-0247
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, calendar, srs]
estimate: 3
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0308: Windowed item distribution and re-balancing scheduler in studyfrog-calendar

## Description

Part of `STORY-0247`. Converts an exam date, linked items, and a chosen preparation window into concrete daily study blocks.

Add a pure `exam_schedule` module in `studyfrog-calendar` implementing windowed item distribution, priority ordering (unstudied/weak first), daily cap handling, and re-balancing.

## Definition of done

- [x] A pure scheduler distributes all linked items across `[max(today, exam_date - N weeks), exam_date - 1 day]`, prioritizing new and lowest-familiarity items in earlier days and spacing follow-up passes before exam day
- [x] Respects daily review budgets and warns cleanly if the requested window cannot fit all items within the budget
- [x] A re-balance function recomputes remaining days when items are added/removed, `exam_date` changes, or planned days are missed, verified by unit and property tests

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Keep the scheduler pure with injected `today` date (P2) and $\le 250$ LOC per file (P6).

### Dependencies

- `STORY-0247`, `TASK-0305`, `TASK-0307`
