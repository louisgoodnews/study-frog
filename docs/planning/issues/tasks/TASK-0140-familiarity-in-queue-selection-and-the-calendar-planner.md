---
id: TASK-0140
type: task
title: "Familiarity in queue selection and the calendar planner"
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
commits: [25c3a452]
pull_requests: []
labels: [m10, srs, calendar, rehearsal]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0140: Familiarity in queue selection and the calendar planner

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add familiarity to the queue builders and the calendar planner.

## Definition of done

- [x] Under a daily budget, due items are chosen by lower familiarity first, and items at or above the threshold are left out
- [x] The calendar planner plans the next review of high-familiarity items later, never past an exam or due date
- [x] Settings hold the threshold

## Resolution

### Outcome

The planner needs no extra rule: the due date of an item already carries the familiarity factor of TASK-0141, which cuts a stretched interval at the stack's exam or due date, and the calendar planner (TASK-0146) plans from those due dates. The threshold is `familiarity_threshold` in `[srs]` of `studyfrog.toml` (default 1, which leaves nothing out; the owner may want a lower default). Run order `least_familiar` and a "less familiar than N %" filter are stored with the run (migration 19).

## Notes

### Dependencies

STORY-0058 and the planner task of STORY-0062.
