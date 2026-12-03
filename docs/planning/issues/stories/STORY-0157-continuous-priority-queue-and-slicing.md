---
id: STORY-0157
type: story
title: "Continuous Priority Queue and Anti-Paralysis Slicing"
status: done
resolution: completed
priority: medium
epic: EPIC-052
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, srs]
estimate: 5
created: 2026-11-13
updated: 2026-11-13
---

# STORY-0157: Continuous Priority Queue and Anti-Paralysis Slicing

## User story

Implement continuous priority queue slicing: calculate effective priority from urgency, retrievability, and priority, truncating queues to user-defined limits.

## Acceptance criteria

- [x] Effective priority function blends item priority, memory retrievability, and familiarity
- [x] Queue builder slices overdue items to user-configured daily session budgets
- [x] High-priority cards are protected from being starved by low-priority backlog mountains

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Overcoming spaced repetition review backlog burnout.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-052
