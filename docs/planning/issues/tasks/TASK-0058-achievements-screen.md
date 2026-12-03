---
id: TASK-0058
type: task
title: "Achievements screen and announcements"
status: done
resolution: completed
priority: medium
story: STORY-0027
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a637a6a1]
pull_requests: []
labels: [m7, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0058: Achievements screen and announcements

## Description

Achievements screen and announcements.

## Definition of done

- [x] Screen lists unlocked achievements with their date and the others with a progress bar and value / threshold
- [x] A new unlock shows in the status bar when a run ends or the screen opens
- [x] Accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The announcement uses the status-bar notice (dismissable), not a separate toast layer. Checks run when the screen opens, when a run ends and after a suggested rating was applied.

### Dependencies

TASK-0057.
