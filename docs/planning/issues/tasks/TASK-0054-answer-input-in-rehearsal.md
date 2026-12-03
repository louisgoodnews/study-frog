---
id: TASK-0054
type: task
title: "Answer input in rehearsal"
status: done
resolution: completed
priority: medium
story: STORY-0025
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [264ba850]
pull_requests: []
labels: [m6, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0054: Answer input in rehearsal

## Description

Answer-mode runs existed but gave no feedback.

Answer input in rehearsal.

## Definition of done

- [x] Submitting a typed answer asks for a comparison; the result shows the match, the verdict and the suggested rating
- [x] The user still rates by hand; a failed or late comparison never blocks rating
- [x] The service compares against a card (back) or a question (reference, accepted, rubric, min_score)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`service::compare`, `Effect::ScoreAnswer`, `Msg::AnswerScored`. The score is not stored with the run event yet (that needs a schema change; see STATUS).

### Dependencies

TASK-0052.
