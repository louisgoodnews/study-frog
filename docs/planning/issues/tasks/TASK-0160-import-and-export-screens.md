---
id: TASK-0160
type: task
title: "Import and export screens"
status: done
resolution: completed
priority: medium
story: STORY-0065
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e70827e5]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0160: Import and export screens

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the dialogs on the service functions.

## Definition of done

- [x] A dialog picks the format and the scope, shows the preview and the result
- [x] Starting an export opens a modal that asks for the export mode: Default (without scheduling) or Advanced, whose only option for now is to include scheduling (review history and schedule), and export and import are reachable from the Create menu, a stack's menu and Settings under Data

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The export and import tasks of this story.
