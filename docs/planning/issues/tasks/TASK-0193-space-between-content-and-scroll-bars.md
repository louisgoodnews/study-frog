---
id: TASK-0193
type: task
title: "Space between content and scroll bars"
status: done
resolution: completed
priority: medium
story: STORY-0072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c66c5b92]
pull_requests: []
labels: [m10, ui]
estimate: 1
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0193: Space between content and scroll bars

## Description

The owner asked on 2026-11-03, after trying the 0.3.1 build: widgets next to a scroll bar need padding, and the rehearsal view needs a progress bar against the items still open.

Scroll bars floated over the content, so widgets and table edges ran under them.

## Definition of done

- [x] A scroll bar no longer overlaps the content next to it, in every scroll area, in both themes
- [x] The reserved width is set once in the theme

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`theme::apply` sets `spacing.scroll.floating_allocated_width` to 12 and `bar_outer_margin` to 4, so a floating bar reserves its own width everywhere. Checked on the stack page and help in screenshots and by a test of the style.
