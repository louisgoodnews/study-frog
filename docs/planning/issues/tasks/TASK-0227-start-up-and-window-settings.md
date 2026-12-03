---
id: TASK-0227
type: task
title: "Start-up and window settings"
status: done
resolution: completed
priority: medium
story: STORY-0081
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f1c80787]
pull_requests: []
labels: [m11, ui, app]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0227: Start-up and window settings

## Description

The owner asked on 2026-11-03 for a dark and a light mode and for UI settings in the application, and for an epic for them.

Settings for how the application starts.

## Definition of done

- [x] The start screen can be Home, Library or the screen left last
- [x] The sidebar can start folded or shown
- [x] The window's size and place (and whether it was maximised) can be remembered and restored, with a check that it lies on a screen that is there
- [x] All three are in the Appearance tab

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The window size goes through the viewport builder at start-up and is written when the window closes or resizes.

Built on 2026-11-03: start screen (home, library, last), sidebar folded at start and the window's size, place and maximised state remembered once it has settled; the saved window is read before the first frame.

### Dependencies

TASK-0221.
