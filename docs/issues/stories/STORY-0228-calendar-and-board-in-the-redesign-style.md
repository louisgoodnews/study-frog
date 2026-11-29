---
id: STORY-0228
type: story
title: "Calendar and Board in the redesign style"
status: done
epic: EPIC-073
parents: ['EPIC-073']
estimate: 5
labels: [m14, ui]
acceptance_criteria:
  - "Calendar and Board use the redesign cards and gradient headline"
  - "Views (month, week, day, board columns) and actions are unchanged"
  - "Tooltips on every text button"
---

## Context
EPIC-073 (whole-app redesign with a new theme, violet to pink as the identity, all six accents kept; decided 2026-11-25).

## Description
Apply the redesign components to the Calendar (all views) and the Board screens. Presentation only.

## Acceptance Criteria
- STORY-0226.

## Design Notes
Colours come from palette_of / style_of, never literals. Contrast targets are those of tests/appearance_apca.rs (APCA, EPIC-036).

## Dependencies


## Open Questions
None.

## Verification note
Verified 2026-11-29 (EPIC-073, batch A): visual check at 1280 by 800 in light and dark (`--screenshot`); all criteria hold. APCA suite `tests/appearance_apca.rs` passes 6 of 6; `tests/text_button_tooltips.rs` passes 2 of 2 (every text button has a hover explanation).
