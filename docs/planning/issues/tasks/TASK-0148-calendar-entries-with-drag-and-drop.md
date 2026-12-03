---
id: TASK-0148
type: task
title: "Calendar entries with drag and drop"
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
commits: [cb6e5e2d]
pull_requests: []
labels: [m10, ui, calendar]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0148: Calendar entries with drag and drop

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Wire the planner and the move into the calendar screen.

## Definition of done

- [x] The calendar shows the entries, told apart from planned sessions, and a click opens the stack
- [x] Dragging moves an entry; the menu offers the same with a date picker and the keyboard
- [x] A setting turns automatic entries off, and the accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The planner and the move tasks of this story.
