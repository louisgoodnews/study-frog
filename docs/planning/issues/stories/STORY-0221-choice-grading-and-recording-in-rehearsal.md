---
id: STORY-0221
type: story
title: "Choice grading in rehearsal: reuse the mock exam rules and record the result like a typed answer"
status: done
resolution: completed
priority: medium
epic: EPIC-072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [01b9a1a3, 93750d2c, 36ad7d65]
pull_requests: []
labels: [m14, rehearsal]
estimate: 5
created: 2026-11-25
updated: 2026-11-27
---

# STORY-0221: Choice grading in rehearsal: reuse the mock exam rules and record the result like a typed answer

## User story

Connect a rehearsal choice item to the existing objective grading, and record the outcome in the run like a typed answer.

## Acceptance criteria

- [x] Reuses exam_answer grading (`choice_grade.rs` calls `exam_answer::grade_objective`)
- [x] Suggested rating and recording follow typed answers (`service/choice.rs` uses `suggested_rating`, as typed answers do)
- [x] Tests for the five cases above (`rehearsal/tests/choice_grading.rs`: 8 tests, all pass)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Grading exists for the mock exam; rehearsal needs the same rules for ordinary items.

### Design Notes

Keep the rehearsal engine's action names unchanged; add the choice variant to the existing answer path.

### Dependencies

- STORY-0220.
