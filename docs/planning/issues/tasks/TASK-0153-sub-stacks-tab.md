---
id: TASK-0153
type: task
title: "Sub-stacks tab"
status: done
resolution: completed
priority: medium
story: STORY-0064
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c68ebd2a]
pull_requests: []
labels: [m10, ui]
estimate: 2
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0153: Sub-stacks tab

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the tree view from the library's stack rows.

## Definition of done

- [x] The tab shows the tree of sub-stacks with status, progress, due date and familiarity and opens a sub-stack on a click
- [x] The tree folds open and closed and a stack without sub-stacks shows an empty state

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

STORY-0063.
