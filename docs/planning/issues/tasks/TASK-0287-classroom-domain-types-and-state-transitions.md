---
id: TASK-0287
type: task
title: "Classroom domain types and pure state transitions in studyfrog-core"
status: done
resolution: completed
priority: medium
story: STORY-0208
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f0cbee95, 6720887b, d81db19d]
pull_requests: []
labels: [m14, core]
estimate: 2
created: 2026-11-23
updated: 2026-11-23
---

# TASK-0287: Classroom domain types and pure state transitions in studyfrog-core

## Description

Part of `STORY-0208`. All classroom domain types and invariants belong in `studyfrog-core` so storage, agent orchestration, and UI share one typed representation.

Add a `classroom` module to `studyfrog-core` with plain structs/enums and pure free functions for session creation, turn appending, solo/group assignment validation, submission locking, and grade recording.

## Definition of done

- [x] `studyfrog-core` defines pure data structs and enums for `ClassroomSession`, `Participant`, `ChatTurn`, `Assignment`, `GroupRoster`, `Submission`, and `GradeReport`
- [x] Pure free functions validate state transitions (append turn, assign task, submit answer, record grade) and reject invalid operations
- [x] Unit tests cover all transitions and edge cases with zero inherent `impl` blocks and files $\le 250$ LOC

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Follow Invariant P1 (pure free functions) and P6 ($\le 250$ LOC per file).
- Keep all timestamps as `UnixMs` and identifiers as `Uid`.

### Dependencies

- `STORY-0208`
