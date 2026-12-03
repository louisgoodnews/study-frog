---
id: TASK-0305
type: task
title: "Exam plan, preparation window, and linked target types in studyfrog-calendar"
status: done
resolution: completed
priority: medium
story: STORY-0246
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, calendar, core]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0305: Exam plan, preparation window, and linked target types in studyfrog-calendar

## Description

Part of `STORY-0246`. Establishes the shared data model for the Exam Scheduler across storage, scheduling algorithms, service, and UI.

Add a pure `exam_plan` module in `studyfrog-calendar` defining `ExamPlan`, `PrepWindow`, `ExamTarget`, and `ExamScheduleBlock` plus validation free functions.

## Definition of done

- [x] Pure data types represent `ExamPlan`, `PrepWindow` (`UserWeeks` | `Proposed`), `ExamTarget` (`Stack` | `Item`), and `ExamScheduleBlock`
- [x] Pure validation functions reject invalid exam dates or zero-week windows
- [x] Unit tests cover construction and validation with zero inherent `impl` blocks and files $\le 250$ LOC

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Follow ADR 0001 crate layering and Invariant P1 (zero inherent `impl` blocks).

### Dependencies

- `STORY-0246`
