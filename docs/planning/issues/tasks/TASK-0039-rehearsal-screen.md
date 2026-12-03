---
id: TASK-0039
type: task
title: "Rehearsal screen"
status: done
resolution: completed
priority: medium
story: STORY-0017
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [94be6e65]
pull_requests: []
labels: [m4, ui, rehearsal]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0039: Rehearsal screen

## Description

docs/research/ui-guidelines.md.

Rehearsal screen.

## Definition of done

- [x] Keyboard-first: space flips, 1-4 rate, s skips, p pauses
- [x] Shows prompt and timer only (distraction-free)
- [x] Every step goes through studyfrog-service::record_step

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Latency is engine time: the shell writes the egui time into `State::now` each frame, `update` turns it into the engine's millisecond timestamps and calls the pure `step` itself, and each step becomes a `RecordStep` effect handled by `studyfrog-service`. Content is loaded lazily with a 3-item look-ahead. Key map and behaviour: docs/specs/rehearsal-run.md. 8 logic tests over a real vault (spaced run saved into the schedule, practice-only run leaves it alone, stray keys ignored, pause excluded from latency, abort, unreadable item), 7 headless widget tests including keyboard-only operation and an accessibility audit of every state.

### Dependencies

TASK-0037, TASK-0073.
