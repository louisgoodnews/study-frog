---
id: STORY-0129
type: story
title: "Exam mode help and control protocol"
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
labels: [m12, docs, ui, app]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# STORY-0129: Exam mode help and control protocol

## User story

Help page (TASK-0241); control commands (TASK-0242).

## Acceptance criteria

- [x] The in-app help has an Exam mode page (rules, scoring, grade table, result) linked from the Rehearsing page, the keyboard page and the FAQ
- [x] studyfrog --control-stdio and studyfrog ctl can set up an exam (rehearse setup --mode exam), start it, type and submit answers (rehearse type, rehearse submit, rehearse answer), read the locked answers and the result in state, and finish (rehearse finish); refused actions answer with an error; tested in a headless session against a real vault

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

An agent or a learner needs to know the rules; agents need to drive an exam like the window does.

### Design Notes

`docs/help/exam-mode.md`; `control_words.rs`, `control_plan.rs`, `control_parts.rs`, `control_help.rs`.

### Dependencies

STORY-0128, STORY-0124.
