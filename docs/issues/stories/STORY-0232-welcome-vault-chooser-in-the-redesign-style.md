---
id: STORY-0232
type: story
title: "Welcome (vault chooser) in the redesign style"
status: done
epic: EPIC-073
parents: ['EPIC-073']
estimate: 3
labels: [m14, ui]
acceptance_criteria:
  - "The screen uses the redesign components: a gradient headline (view/gradient_panel.rs), redesign cards (view/home_hero.rs card) and the palette and style tokens (theme/style.rs)"
  - "Every control, action, message and control-protocol answer of the screen keeps its behaviour"
  - "Every text button has a tooltip (tests/text_button_tooltips.rs)"
  - "Light and dark both pass a screenshot check at 1280 by 800"
---

## Context
EPIC-073 restyles every screen of the application. Screens already done: Home, stack page, library, rehearsal, reports, settings, help, calendar, board, diary, achievements, graph, assistant and classroom. This story covers a screen that is still in the old look.

## Description
The first screen before a vault is open: the vault list, the open and create actions, and the recent vaults, in the redesign style.

## Acceptance Criteria
- [x] Redesign components on the screen
- [x] Behaviour and control-protocol answers unchanged
- [x] Tooltips on every text button
- [x] Screenshot check in both themes at 1280 by 800

## Design Notes
Presentation only. Colours come from palette_of or style_of; no literal font sizes.

## Dependencies
- STORY-0226 (palette tokens, done).

## Open Questions
None.

## Verification note
Verified 2026-11-29 (EPIC-073, batch A): visual check at 1280 by 800 in light and dark (`--screenshot`); all criteria hold. APCA suite `tests/appearance_apca.rs` passes 6 of 6; `tests/text_button_tooltips.rs` passes 2 of 2 (every text button has a hover explanation).
