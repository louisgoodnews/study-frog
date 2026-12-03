---
id: TASK-0146
type: task
title: "Plan the next reviews as calendar entries"
status: done
resolution: completed
priority: medium
story: STORY-0062
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a5d3975a]
pull_requests: []
labels: [m10, calendar, core]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0146: Plan the next reviews as calendar entries

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Implement the planner in studyfrog-calendar from the schedule of every item.

## Definition of done

- [x] A pure function groups due dates into entries per stack and day with the item count and the stack's size
- [x] Complete and on-hold stacks and items produce no entries
- [x] Property tests cover grouping and skipping, and 10k items plan within a measured budget

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The data model task of STORY-0061.
