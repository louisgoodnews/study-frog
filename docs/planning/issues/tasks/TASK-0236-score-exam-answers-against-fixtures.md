---
id: TASK-0236
type: task
title: "Score exam answers against fixtures"
status: done
resolution: completed
priority: medium
story: STORY-0127
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, service, slm]
estimate: 2
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0236: Score exam answers against fixtures

## Description

Part of STORY-0127.

Reuses `compare::score_item_answer` and `record_answer_score`; `tests/exam.rs` with its fixtures.

## Definition of done

- [x] Fixture vault tests score card answers against back and question answers against reference, accepted synonyms and rubric with the word-matching runtime, and the scores land in the run's answer scores

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

No new comparison code: the exam uses exactly the scoring of typed answers.

### Dependencies

TASK-0234.
