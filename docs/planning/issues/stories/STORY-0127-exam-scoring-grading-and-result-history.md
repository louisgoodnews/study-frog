---
id: STORY-0127
type: story
title: "Exam scoring, grading and result history"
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
commits: [195adbc3]
pull_requests: []
labels: [m12, service, slm]
estimate: 5
created: 2026-11-08
updated: 2026-11-13
---

# STORY-0127: Exam scoring, grading and result history

## User story

Scoring against fixtures (TASK-0236); grading, storing and history (TASK-0237).

## Acceptance criteria

- [x] Every exam answer is scored with the semantic comparison engine (cards against back; questions against reference, accepted and rubric) and the score is stored with the run
- [x] Finishing an exam computes the percentage over all exam items (unanswered and unscored items count 0), its grade and pass or fail, stores the exam result and returns it; tested against fixture vaults with the built-in word-matching runtime
- [x] The run history used by the Runs report carries the exam result of each exam run

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The result of an exam must be reproducible from what is stored, not only from what the window kept.

### Design Notes

`studyfrog-service/src/exam.rs`; `run_history.rs` gains the result.

### Dependencies

STORY-0126.
