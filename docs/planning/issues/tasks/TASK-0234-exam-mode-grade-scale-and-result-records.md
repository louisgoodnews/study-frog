---
id: TASK-0234
type: task
title: "Exam mode, grade scale and exam result records"
status: done
resolution: completed
priority: medium
story: STORY-0126
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, core, store]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0234: Exam mode, grade scale and exam result records

## Description

Part of STORY-0126.

`studyfrog-core/src/exam.rs` (grade scale, percent aggregation, exam plan), `studyfrog-store/src/exam_results.rs`, `schema_exam.rs`.

## Definition of done

- [x] RunMode::Exam with run_mode_name exam and its inverse, the nine grades with letter, German grade and words, and exam_grade(percent) tested at every band boundary
- [x] Migration 25 widens the run table's mode check to exam (rows kept) and adds the exam_result table; insert, load and list are tested

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Percentages are compared in tenths so floating error never moves a grade.

### Dependencies

STORY-0125.
