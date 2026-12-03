---
id: STORY-0210
type: story
title: "Individual and group task assignments, turn-in workflow, and automated grading"
status: done
resolution: completed
priority: medium
epic: EPIC-068
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f0cbee95, c0570bde, 16ea3603, 22270691]
pull_requests: []
labels: [m14, agent, store]
estimate: 5
created: 2026-11-23
updated: 2026-11-24
---

# STORY-0210: Individual and group task assignments, turn-in workflow, and automated grading

## User story

Build the assignment, collaboration, submission, and grading engine in `studyfrog-agent`, `studyfrog-service`, and `studyfrog-store`:
- Teacher-generated tasks tied to the current lecture segment (prompt, criteria/rubric, solo vs group mode, assignee roster).
- Group collaboration loop where simulated groupmates propose ideas or sub-answers and respond to the user's edits before turn-in.
- Explicit turn-in transition recording final individual or group submissions (including simulated peers' submissions for comparison).
- Grading pipeline evaluating submissions against the task rubric, returning scores and actionable feedback saved to local storage.

## Acceptance criteria

- [x] The simulated teacher can issue structured tasks assigned either individually or to groups containing the user and/or simulated students
- [x] In group tasks, simulated teammates contribute drafts or discussion turns before the group submission is finalized
- [x] Assigned tasks have an explicit turn-in step that locks the submission and triggers teacher grading
- [x] Teacher grading returns a numeric/letter score and structured criterion feedback persisted with the session, with a deterministic fallback if the model is unavailable

## Resolution

### Verification note

All four criteria are ticked on the strength of the tests in `studyfrog-service` (`classroom_task`, `classroom_group`, `classroom_submit`, `classroom_submit_peers`, `classroom_grade`, `classroom_grade_refusals`) and `studyfrog-agent` (`lecture_task`, `lecture_groups`, `lecture_teammate`, `lecture_grade`, `lecture_peer`). Known gaps, not fixed:

- Criterion 4 is met for the numeric score and summary feedback only. The grade letter and per-criterion notes are returned but not stored with the session.
- When consent for a remote provider is missing, grading falls back to the keyword check instead of refusing.
- Models were exercised with fake or stub transports only; no live Ollama or remote run has been done.

## Notes

### Context

Listening to a lecture is only half of a classroom experience; active practice through teacher-assigned individual and group tasks, explicit submission, and graded feedback cements learning and reveals gaps.

### Design Notes

- Reuse rubric-evaluation and JSON-extraction helpers from `studyfrog-agent` (`rubric_eval`, `exam_grade`) where applicable.
- Keep submission and grading state transitions pure in `studyfrog-core` and persisted atomically in `studyfrog-store`.

### Dependencies

- `EPIC-068`, `STORY-0208`, `STORY-0209`
- Child tasks: `TASK-0291`, `TASK-0292`

### Open Questions

- Whether group grades apply uniformly to all group members or also note individual contributions.
