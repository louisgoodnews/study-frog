---
id: TASK-0235
type: task
title: "Exam rules in the rehearsal engine"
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
labels: [m12, rehearsal]
estimate: 2
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0235: Exam rules in the rehearsal engine

## Description

Part of STORY-0126.

`studyfrog-rehearsal/src/exam.rs`, new `StepError` variants, `tests/exam_rules.rs`.

## Definition of done

- [x] In an exam the engine refuses flip, skip, rate and mark with a named error and refuses blank answers
- [x] A submitted answer is locked (one AnswerSubmitted per item) and the next item is shown at once; property tests cover arbitrary input sequences

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

No new actions: the existing `SubmitAnswer` is the only way forward.

### Dependencies

TASK-0234.
