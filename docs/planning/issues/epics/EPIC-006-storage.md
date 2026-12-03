---
id: EPIC-006
type: epic
title: "Storage"
status: done
resolution: completed
priority: medium
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m2, store]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-006: Storage

## Summary

Storage split per ADR 0003: files authoritative for content, SQLite for history and derived index.

`studyfrog-store` is the only crate doing storage I/O.

## Acceptance criteria

- [x] SQLite schema with migrations; vault scanner keeps the index current
- [x] Renaming a file keeps its history (id-based)
- [x] Index can be dropped and rebuilt from files

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0011, STORY-0012.

### Dependencies

EPIC-005 (parsing).
