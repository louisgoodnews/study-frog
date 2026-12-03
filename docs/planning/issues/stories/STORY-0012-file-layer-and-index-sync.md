---
id: STORY-0012
type: story
title: "File layer and index sync"
status: done
resolution: completed
priority: medium
epic: EPIC-006
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m2, store]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0012: File layer and index sync

## User story

File layer and index sync.

## Acceptance criteria

- [x] Vault scan parses and indexes 10k notes under budget
- [x] Incremental reindex by content hash
- [x] File changes picked up by a watcher

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Reconcile files and index by id and hash.

### Design Notes

Children: TASK-0027, TASK-0028, TASK-0029.

### Dependencies

Parent epic EPIC-006.
