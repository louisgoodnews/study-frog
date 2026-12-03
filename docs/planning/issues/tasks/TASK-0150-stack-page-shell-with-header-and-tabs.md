---
id: TASK-0150
type: task
title: "Stack page shell with header and tabs"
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
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0150: Stack page shell with header and tabs

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the shell on the shared tab widget and move the existing content into tabs.

## Definition of done

- [x] A stack opens with a header, a tab bar with an overflow menu and the last tab remembered per stack
- [x] Existing content (description, PDFs, items, due date) is reachable from a tab or from the stack detail view

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The specification task of this story and STORY-0060.
