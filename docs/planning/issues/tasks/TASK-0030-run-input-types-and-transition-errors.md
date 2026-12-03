---
id: TASK-0030
type: task
title: "Run input types and transition errors"
status: done
resolution: completed
priority: medium
story: STORY-0013
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [332e4e2f]
pull_requests: []
labels: [m3, rehearsal, core]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0030: Run input types and transition errors

## Description

Event and run types already landed in core (TASK-0015); this task adds the engine's input and error types (re-scoped from 'Run event types').

Run input types and transition errors.

## Definition of done

- [x] Input enum with monotonic timestamp (Start, Flip, Skip, SubmitAnswer, Rate, Pause, Resume, Abort); showing the next item and finishing are automatic
- [x] Typed transition error for inputs invalid in the current state

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`Action`/`Input` (timestamped), `StepOutput`, `StepError` (9 variants, hand-written Display delegating to a free function). `Session` holds the run, working queue, cursor, item phase and timers.

### Dependencies

TASK-0015.
