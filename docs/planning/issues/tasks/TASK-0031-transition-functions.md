---
id: TASK-0031
type: task
title: "Transition functions"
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
labels: [m3, rehearsal]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0031: Transition functions

## Description

Pure functions over RunState; no clock.

Transition functions.

## Definition of done

- [x] `step` implements Idle -> Running <-> Paused -> Finished|Aborted
- [x] Events emitted per spec with correct seq numbers
- [x] proptest: any input sequence keeps invariants (seq contiguous, no events after end)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`step(&mut Session, Input)` validates before mutating, so refusals leave the session unchanged (tested for 10 cases). Start shows the first item; rating or skipping shows the next or finishes. Abort is allowed from Idle. Free-text answers need answer mode; Flip reveals in either mode. Property test: random action sequences keep seq contiguous, at most one terminal event, no input accepted after the end.

### Dependencies

TASK-0030.
