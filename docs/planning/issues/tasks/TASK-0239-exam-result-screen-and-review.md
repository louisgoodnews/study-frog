---
id: TASK-0239
type: task
title: "Exam result screen and review"
status: done
resolution: completed
priority: medium
story: STORY-0128
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, ui]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0239: Exam result screen and review

## Description

Part of STORY-0128.

`view/exam_result.rs`, `exam_ui.rs`.

## Definition of done

- [x] After the last answer the screen shows Grading, then the percentage, grade badge, pass or fail and one card per item with answer, reference and score; tested in the harness

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Scores arrive asynchronously; grading starts once every submitted answer has a score or failed to get one.

### Dependencies

TASK-0238.
