---
id: TASK-0306
type: task
title: "SQLite migration and repository for exam plans, item links, and schedule blocks"
status: done
resolution: completed
priority: medium
story: STORY-0246
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, store]
estimate: 3
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0306: SQLite migration and repository for exam plans, item links, and schedule blocks

## Description

Part of `STORY-0246`. Persists exam schedules and item associations locally in the vault's SQLite index.

Add the next SQLite migration and `exam_plan` store module in `studyfrog-store` with atomic CRUD operations and round-trip tests.

## Definition of done

- [x] A new sequential SQLite migration in `studyfrog-store` creates tables for `exam_plan`, `exam_target`, and `exam_schedule_block`
- [x] Transactional repository functions save, load, list, update, and delete exam plans and their linked targets/blocks
- [x] Store integration tests verify full round-trip persistence across reopen and cascading deletes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Keep migrations idempotent and follow existing `studyfrog-store` schema conventions.

### Dependencies

- `STORY-0246`, `TASK-0305`
