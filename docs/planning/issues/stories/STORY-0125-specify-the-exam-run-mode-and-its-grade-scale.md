---
id: STORY-0125
type: story
title: "Specify the exam run mode and its grade scale"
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
labels: [m12, docs, rehearsal]
estimate: 2
created: 2026-11-08
updated: 2026-11-13
---

# STORY-0125: Specify the exam run mode and its grade scale

## User story

Write `docs/specs/exam-mode.md` from EPIC-033 and PLANNED_FEATURES.md section 1, deciding the open details (rounding, unanswered items, abort, countdown, schedule effect, notes).

## Acceptance criteria

- [x] docs/specs/exam-mode.md defines the exam rules (one-way progression, no skipping, no going back, no peeking, no advancing without a non-empty written answer, answers locked on submission, no manual rating)
- [x] The spec defines how each answer is scored (cards against back, questions against reference, accepted and rubric), how the exam percentage is aggregated and rounded, and the full grade table from A+ / 1+ to F / 5.0 with the 60 % pass threshold
- [x] The spec defines what is stored (run mode name, exam result record), what an aborted or timed-out exam means, and what the control protocol offers

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

EPIC-033 needs one written source of truth for the rules before engine, service and UI are built.

### Design Notes

The rehearsal spec (`docs/specs/rehearsal-run.md`) links to it; the scoring spec stays the reference for a single comparison.
