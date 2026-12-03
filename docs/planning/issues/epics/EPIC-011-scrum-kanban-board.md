---
id: EPIC-011
type: epic
title: "Scrum/kanban board"
status: done
resolution: completed
priority: medium
milestone: MS-005
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m5, board]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-011: Scrum/kanban board

## Summary

Task tracking inside the learning app.

Pure board model in `studyfrog-board`, persisted in SQLite (ADR 0003).

## Acceptance criteria

- [x] Columns with WIP limits; WIP is enforced (property-tested)
- [x] Drag and push semantics work in the UI
- [x] The board persists across restarts

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0021, STORY-0022.

### Dependencies

M4 exit.

### Open Questions

Scrum sprints are out of scope for M5 (kanban with story points only); revisit if wanted.
