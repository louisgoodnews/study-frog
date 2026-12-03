---
id: TASK-0151
type: task
title: "Summary tab"
status: done
resolution: completed
priority: medium
story: STORY-0063
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c33053fc]
pull_requests: []
labels: [m10, ui, report]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0151: Summary tab

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the data functions and the Summary view.

## Definition of done

- [x] Four cards show completed, updated, created and due soon for 7 days
- [x] A ring chart shows the status overview, a bar chart the priorities and a table the types, each with values in text
- [x] An activity feed lists recent changes, with an empty state
- [x] A Sub-stacks section lists the sub-stacks with status, progress and familiarity
- [x] Nothing loads until the tab opens

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The shell task and STORY-0061.
