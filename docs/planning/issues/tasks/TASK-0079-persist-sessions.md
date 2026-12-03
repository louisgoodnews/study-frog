---
id: TASK-0079
type: task
title: "Persist sessions"
status: done
resolution: completed
priority: medium
story: STORY-0020
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a837d4d1]
pull_requests: []
labels: [m5, store, service]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0079: Persist sessions

## Description

ADR 0003: calendar data is authoritative in SQLite.

Persist sessions.

## Definition of done

- [x] Schema v4 stores sessions and cancelled dates
- [x] Create, edit, delete and list sessions through the service
- [x] Sessions survive a restart; deleting a stack does not delete its sessions (the link just becomes empty)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Schema v4 `session` + `session_cancelled` (CHECK constraints on times, durations, repeat and end kinds); `studyfrog-store::sessions`; service `planning` (validated save, delete, cancel one occurrence). Sessions reference stacks by uid without a foreign key, so removing a stack never deletes sessions. Survives a restart (tested).

### Dependencies

TASK-0044.
