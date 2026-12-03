---
id: TASK-0026
type: task
title: "Migration runner"
status: done
resolution: completed
priority: medium
story: STORY-0011
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d6047d2c]
pull_requests: []
labels: [m2, store]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0026: Migration runner

## Description

PRAGMA user_version.

Migration runner.

## Definition of done

- [x] Ordered SQL migrations applied transactionally
- [x] Applies on an empty DB and on the previous version
- [x] Refuses a DB newer than the app

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`Migration { version, name, sql }` slice in schema.rs; `migrate` is a free function. Each step runs in its own transaction together with the `user_version` bump; a failed step rolls back; a newer database is refused without being touched.

### Dependencies

TASK-0025.
