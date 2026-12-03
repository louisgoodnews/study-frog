---
id: EPIC-071
type: epic
title: "In-house logging and debugging: studyfrog-log and studyfrog-debug, written without external crates"
status: done
resolution: completed
priority: medium
milestone: MS-017
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [858b907d, 4a8be8ec, df8bb4cb]
pull_requests: []
labels: [m14, tooling]
created: 2026-11-25
updated: 2026-11-25
---

# EPIC-071: In-house logging and debugging: studyfrog-log and studyfrog-debug, written without external crates

## Summary

StudyFrog logs through its own code today (STORY-0122), and it has no helpers for debugging a running session. The
project's rules (P1 no OOP, P10 build versus buy) favour small, owned code where the need is small. Logging and
debugging are such a need.

Two new crates. `studyfrog-log` is the logging API and has no studyfrog dependency. `studyfrog-debug` builds timers,
dumps, checks and counters on it. Application wiring is not part of this epic's first story.

## Acceptance criteria

- [x] `studyfrog-log` crate (STORY-0219)
- [x] `studyfrog-debug` crate (STORY-0219)
- [x] Both crates pass the project's structural gates (no inherent impl, line limits, dependency table)

## Resolution

### Verification note

Done 2026-11-25: its only story, STORY-0219 (studyfrog-log and studyfrog-debug), is verified (tests pass; no external dependencies).

## Notes

### Design Notes

- The record format is one line: `<unix_ms> <LEVEL> <target> <message> key=value ...`, with quoting for values that need it.
- The level check comes before formatting in every macro and helper, so disabled logging is cheap.
- Each crate's tests run in the owner's gate; the first story was written without building.

### Dependencies

- STORY-0122 (the existing rotating log; the application may move onto the new crate in a later story).
- `scripts/check-deps.sh`, `scripts/check-impls.sh`, `scripts/linecount.sh`.

### Open Questions

- Whether the application's log moves onto `studyfrog-log`, and when. Owner decision.
