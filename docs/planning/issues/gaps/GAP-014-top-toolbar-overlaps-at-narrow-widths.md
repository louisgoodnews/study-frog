---
id: GAP-014
type: gap
title: "The top toolbar overlaps its controls at 800 px wide"
status: resolved
resolution: delivered
priority: medium
area: ui
epic: null
story: null
milestone: null
blocked_by: []
blocks: [TASK-0325, TASK-0326, TASK-0331]
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [layout, window-chrome]
created: 2026-12-20
updated: 2026-12-21
---

# GAP-014: The top toolbar overlaps its controls at 800 px wide

## Current state

At 800 px wide, the global top bar on every screen overlaps. The "StudyFrog" title runs into the clock
icon, the search box is squeezed to a few characters, and the Import button is partly hidden behind the
bell icon and a spinner. Seen on Home, Settings, Homework and Rehearse setup.

## Desired state

The top bar fits its controls at 800 px wide: the title truncates or moves, and no control is covered or
clipped. The fix is in the shared toolbar, not in any one screen.

## Evidence

Screenshots from the layout checks of TASK-0325, TASK-0326 and TASK-0331 (1600x900 and 800x900 captures
of the app, taken in a virtual display on 2026-12-20). Those tasks stay open until this is fixed or the
owner decides it is out of their scope.

## Notes

The exact cause is not yet investigated in code. Start from the toolbar view and its layout widths.
