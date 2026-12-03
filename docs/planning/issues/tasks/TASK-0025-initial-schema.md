---
id: TASK-0025
type: task
title: "Initial schema"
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
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0025: Initial schema

## Description

ADR 0003: rusqlite, bundled SQLite.

Initial schema.

## Definition of done

- [x] Tables for item index, links, reviews, mem state, runs, run events
- [x] WAL mode on; foreign keys on
- [x] Schema documented in docs/specs

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

rusqlite 0.41 with bundled SQLite. Authoritative spec: docs/specs/storage-schema.md. Uids are stored as 26-char ULID text (debuggable, joins are cheap enough). History tables carry no foreign keys to `item`.
