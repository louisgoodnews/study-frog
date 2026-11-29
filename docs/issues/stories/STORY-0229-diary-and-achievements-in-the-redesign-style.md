---
id: STORY-0229
type: story
title: "Diary and Achievements in the redesign style"
status: done
epic: EPIC-073
parents: ['EPIC-073']
estimate: 3
labels: [m14, ui]
acceptance_criteria:
  - "Diary and Achievements use the redesign cards and gradient headline"
  - "Entries, filters, badges and progress keep their data and actions"
  - "Tooltips on every text button"
---

## Context
EPIC-073 (whole-app redesign with a new theme, violet to pink as the identity, all six accents kept; decided 2026-11-25).

## Description
Apply the redesign components to the Diary and Achievements screens. Presentation only.

## Acceptance Criteria
- STORY-0226.

## Design Notes
Colours come from palette_of / style_of, never literals. Contrast targets are those of tests/appearance_apca.rs (APCA, EPIC-036).

## Dependencies


## Open Questions
None.

## Verification note
Verified 2026-11-29 (EPIC-073, batch A): visual check at 1280 by 800 in light and dark (`--screenshot`); all criteria hold. APCA suite `tests/appearance_apca.rs` passes 6 of 6; `tests/text_button_tooltips.rs` passes 2 of 2 (every text button has a hover explanation).
