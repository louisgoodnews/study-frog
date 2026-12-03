---
id: EPIC-007
type: epic
title: "Rehearsal engine"
status: done
resolution: completed
priority: medium
milestone: MS-003
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m3, rehearsal]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-007: Rehearsal engine

## Summary

Rehearsal turns the queue of due items into timed, measured practice (docs/specs/rehearsal-run.md).

Headless engine (any queue order, not only spaced repetition) in `studyfrog-rehearsal`: state machine, latency capture, queue building, persistence of events.

## Acceptance criteria

- [x] A scripted run produces the expected event log
- [x] Latency excludes paused time
- [x] Run results update SRS state and persist
- [x] Crashed runs recover as aborted

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0013, STORY-0014, STORY-0015, STORY-0033.

### Dependencies

M2 exit (parsing, storage). core run/event types exist (TASK-0015).

### Open Questions

Does queue building live here or in the shell (needs due data from the store)? Plan: pure builder here, store query in the shell.
