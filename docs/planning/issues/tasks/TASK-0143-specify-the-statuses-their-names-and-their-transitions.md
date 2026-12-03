---
id: TASK-0143
type: task
title: "Specify the statuses, their names and their transitions"
status: done
resolution: completed
priority: medium
story: STORY-0061
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a18ce0ba, 98d5631a]
pull_requests: []
labels: [m10, docs, decision]
estimate: 2
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0143: Specify the statuses, their names and their transitions

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Write the spec and get the owner's decision before any code.

## Definition of done

- [x] docs/specs/status.md lists each status with its stored value, label, meaning and allowed transitions
- [x] The owner has accepted the names and whether the board columns are bound to statuses

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Written 2026-11-02 in `docs/specs/status.md`. The five names are accepted by the owner. Proposed and awaiting the owner: the global kanban board keeps free-form columns, and a stack's Board tab groups by status (moving a card changes the status); the suggestion thresholds (0.8, 0.5, 0.95 for 30 days).

### Open Questions

Accepted by the owner on 2026-11-02: only a stack's Board tab is bound to statuses; the global board stays free-form.
