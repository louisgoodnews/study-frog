---
id: STORY-0019
type: story
title: "Link graph view"
status: done
resolution: completed
priority: medium
epic: EPIC-009
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m4, ui, perf]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0019: Link graph view

## User story

Link graph view.

## Acceptance criteria

- [x] Force-directed layout in SoA form
- [x] 5k nodes at 60 fps, zero allocation per frame (measured)

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Graph rendering is a benchmarked hot path.

### Design Notes

Children: TASK-0042, TASK-0043.

### Dependencies

Parent epic EPIC-009.
