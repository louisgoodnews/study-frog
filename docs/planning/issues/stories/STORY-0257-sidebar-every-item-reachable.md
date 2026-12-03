---
id: STORY-0257
type: story
title: "Sidebar: every navigation item reachable at 1920 by 1040 and 1280 by 800"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [07028fa0]
pull_requests: []
labels: [m14, ui]
estimate: 2
created: 2026-11-29
updated: 2026-11-29
---

# STORY-0257: Sidebar: every navigation item reachable at 1920 by 1040 and 1280 by 800

## User story

Size the sidebar list from the space actually left above the menu button, measured from the window the same way the button
is placed, and use a tighter gap between the rows so that the full list fits at 1920 by 1040 pixels. At 1280 by 800 the list
scrolls. The screen set, labels, tooltips and navigation do not change.

## Acceptance criteria

- [x] At 1920 by 1040 pixels (1536 by 832 points) every sidebar item is fully visible without clipping
- [x] At 1280 by 800 every sidebar item is reachable by scrolling the list; none is cut off without a way to scroll to it
- [x] At both sizes the floating menu button does not cover any sidebar item
- [x] Behaviour and control-protocol answers are unchanged; only the layout of the list changes
- [x] Light and dark screenshots at both sizes are checked by viewing the pictures

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The sidebar on the left lists the screens. Its scroll area was sized from the available height minus a fixed 56 points kept
free for the floating menu button, and rows were spaced 40 points apart. At 1920 by 1040 pixels the last row (Prompts) was
cut at the bottom of the list, and Console, Settings and Help were below the fold. The fixed margin also did not follow the
window height. Found while checking the redesign screens (EPIC-073).

### Design Notes

- The list's bottom is the window's bottom minus `burger_menu::BUTTON_ROOM` minus a 4 point gap; the button uses the same constant.
- The row gap inside the sidebar is 4 points (was the app-wide 14). Row height (26 points) and colours are unchanged.
- At 1280 by 800 (about 700 points of list height) the full list cannot fit at rest with the button, so the list scrolls there.

### Dependencies

- EPIC-073 (in progress); STORY-0240 (screenshot `--size` fix, done).

### Open Questions

- At 1280 by 800 the list scrolls and Settings and Help sit below the fold at rest. The owner may prefer a more compact row
  height to show all eight items there too.
