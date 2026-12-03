---
id: TASK-0292
type: task
title: "Task turn-in workflow and teacher grading pipeline with structured feedback"
status: done
resolution: completed
priority: medium
story: STORY-0210
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f0cbee95, 16ea3603]
pull_requests: []
labels: [m14, agent, store]
estimate: 3
created: 2026-11-23
updated: 2026-11-24
---

# TASK-0292: Task turn-in workflow and teacher grading pipeline with structured feedback

## Description

Part of `STORY-0210`. Assigned classroom tasks need a clear turn-in action followed by reliable, persisted teacher grading and feedback.

Build submission and grading use cases in `studyfrog-agent` and `studyfrog-service`:
- Explicit turn-in function validating assignment state and persisting final answers.
- Teacher grading prompt and response parser returning structured scores and feedback per rubric criterion.
- Fallback lexical/rubric scorer so turn-in never leaves a submission ungradable if the model times out or returns malformed JSON.

## Definition of done

- [x] Submitting a solo or group task locks the submission in local storage and optionally records simulated peers' submissions
- [x] The teacher grades submitted work against the task rubric via local or remote model, returning numeric score, grade label, per-criterion notes, and summary feedback
- [x] A deterministic keyword/rubric fallback grades submissions if the model call fails, and integration tests verify both model and fallback paths

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Align grading output structure with existing `studyfrog-agent::exam_grade` / `rubric_eval` patterns.

### Dependencies

- `STORY-0210`, `TASK-0291`
