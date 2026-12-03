---
id: TASK-0155
type: task
title: "Roadmap tab"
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
commits: [ab1390f6]
pull_requests: []
labels: [m10, ui, calendar]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0155: Roadmap tab

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the time-axis view as a pure layout function from rows and a zoom level plus a painter.

## Definition of done

- [x] Rows show sub-stacks and items with status, and bars span their dates on a time axis with a today line
- [x] Zoom switches between today, weeks, months and quarters and the view scrolls horizontally
- [x] 1000 rows draw inside the frame budget, measured

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

STORY-0063.
