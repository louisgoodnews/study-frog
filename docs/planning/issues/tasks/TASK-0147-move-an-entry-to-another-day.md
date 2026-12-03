---
id: TASK-0147
type: task
title: "Move an entry to another day"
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
commits: [fa41e439]
pull_requests: []
labels: [m10, core, store]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0147: Move an entry to another day

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the reschedule operation to the service layer with tests over a real vault and database.

## Definition of done

- [x] Moving an entry sets the due date of its items to the new day without changing their memory state
- [x] A moved item stays out of the rehearsal queue until its new day, and the next rehearsal replaces the moved date with the scheduler's own
- [x] A move can be undone, and a move past an exam or due date of the stack produces a warning

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The planner task of this story.
