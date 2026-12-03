---
id: STORY-0128
type: story
title: "Exam mode in the rehearsal screens"
status: done
resolution: completed
priority: medium
epic: EPIC-033
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [195adbc3, e0d673e5]
pull_requests: []
labels: [m12, ui]
estimate: 8
created: 2026-11-08
updated: 2026-11-13
---

# STORY-0128: Exam mode in the rehearsal screens

## User story

Setup and run screen (TASK-0238), result screen and review (TASK-0239), Runs report, diary prompt and screenshots (TASK-0240).

## Acceptance criteria

- [x] The Rehearsal setup offers Exam next to Flip cards and Type answers and explains its rules; the plan of an exam leaves notes out and does not change the schedule
- [x] The exam run screen shows the prompt and a written-answer field only: no show-answer, skip, mark or rating controls, Submit is disabled until the answer is non-empty, a submitted answer is locked and the next item follows
- [x] The result screen shows the final percentage, the grade badge (A+ / 1+ to F / 5.0), pass or fail, and a scrollable review of every item with the written answer, the reference and the score; exam results appear in the Runs report and the diary prompt is pre-filled with the result
- [x] Harness tests cover setup, run and result, and screenshots of the setup, run and result screens were looked at

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The learner meets the exam mode in the Rehearsal screen.

### Design Notes

New modules `exam_ui.rs` (messages, effects, pure update) and `view/exam_result.rs`; `--screen exam-setup|exam|exam-result` for screenshots.

### Dependencies

STORY-0127.
