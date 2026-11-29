---
id: STORY-0257
type: story
title: "Sidebar: every navigation item reachable at 1920 by 1040 and 1280 by 800"
status: done
epic: EPIC-073
parents: ['EPIC-073']
estimate: 2
labels: [m14, ui]
acceptance_criteria:
  - "At 1920 by 1040 pixels (1536 by 832 points at 125 percent scale) every sidebar item, Study, Plan, Insight, Assistant, Prompts, Console, Settings and Help, is fully visible without clipping"
  - "At 1280 by 800 every sidebar item is reachable by scrolling the list; none is cut off at the bottom of the list's viewport without a way to scroll to it"
  - "At both sizes the floating menu button does not cover any sidebar item"
  - "Behaviour and control-protocol answers are unchanged: the same screens open from the same rows, and only the layout of the list changes"
  - "Light and dark screenshots at both sizes are checked by viewing the pictures"
---

## Context
The sidebar on the left lists the screens. Its scroll area was sized from the available height minus a fixed 56 points kept
free for the floating menu button, and rows were spaced 40 points apart. At 1920 by 1040 pixels the last row (Prompts) was
cut at the bottom of the list, and Console, Settings and Help were below the fold. The fixed margin also did not follow the
window height. Found while checking the redesign screens (EPIC-073).

## Description
Size the sidebar list from the space actually left above the menu button, measured from the window the same way the button
is placed, and use a tighter gap between the rows so that the full list fits at 1920 by 1040 pixels. At 1280 by 800 the list
scrolls. The screen set, labels, tooltips and navigation do not change.

## Acceptance Criteria
- [x] At 1920 by 1040 pixels (1536 by 832 points) every sidebar item is fully visible without clipping
- [x] At 1280 by 800 every sidebar item is reachable by scrolling the list; none is cut off without a way to scroll to it
- [x] At both sizes the floating menu button does not cover any sidebar item
- [x] Behaviour and control-protocol answers are unchanged; only the layout of the list changes
- [x] Light and dark screenshots at both sizes are checked by viewing the pictures

## Design Notes
- The list's bottom is the window's bottom minus `burger_menu::BUTTON_ROOM` minus a 4 point gap; the button uses the same constant.
- The row gap inside the sidebar is 4 points (was the app-wide 14). Row height (26 points) and colours are unchanged.
- At 1280 by 800 (about 700 points of list height) the full list cannot fit at rest with the button, so the list scrolls there.

## Dependencies
- EPIC-073 (in progress); STORY-0240 (screenshot `--size` fix, done).

## Open Questions
- At 1280 by 800 the list scrolls and Settings and Help sit below the fold at rest. The owner may prefer a more compact row
  height to show all eight items there too.
