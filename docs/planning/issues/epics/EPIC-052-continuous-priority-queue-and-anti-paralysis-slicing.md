---
id: EPIC-052
type: epic
title: "Continuous Priority Queue and Anti-Paralysis Slicing"
status: done
resolution: completed
priority: medium
milestone: MS-015
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, srs, rehearsal]
created: 2026-11-13
updated: 2026-11-13
---

# EPIC-052: Continuous Priority Queue and Anti-Paralysis Slicing

## Summary

Accumulated backlogs are the primary cause of spaced repetition system abandonment. Students faced with 500+ overdue cards experience cognitive paralysis.

Implement continuous priority queue slicing: combine numerical priority, memory retrievability, and familiarity into an effective priority score that bounds daily sessions to user budgets.

## Acceptance criteria

- [x] Effective priority function blends user card priority, retrievability gap, and familiarity
- [x] Queue builder slices daily overdue queues to user-configured session budgets
- [x] High-priority urgent cards are guaranteed review even under heavy overdue backlogs
- [x] Review session summary provides cognitive burnout prevention pacing feedback

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.
