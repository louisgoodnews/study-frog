---
id: TASK-0139
type: task
title: "Needs-attention card and least-familiar run order"
status: done
resolution: completed
priority: medium
story: STORY-0059
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [882361bb]
pull_requests: []
labels: [m10, ui, rehearsal]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0139: Needs-attention card and least-familiar run order

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the card and the run order, reusing the queue builders.

## Definition of done

- [x] Home shows a 'Needs attention' card with reasons
- [x] Run setup offers 'least familiar first' as an order and as a filter
- [x] Each is covered by headless view tests

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

STORY-0058.
