---
id: STORY-0232
type: story
title: "Welcome (vault chooser) in the redesign style"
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
commits: [a75447d6, 460a58bf, 19df1eec, b9c33d4b]
pull_requests: []
labels: [m14, ui]
estimate: 3
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0232: Welcome (vault chooser) in the redesign style

## User story

The first screen before a vault is open: the vault list, the open and create actions, and the recent vaults, in the redesign style.

## Acceptance criteria

- [x] Redesign components on the screen
- [x] Behaviour and control-protocol answers unchanged
- [x] Tooltips on every text button
- [x] Screenshot check in both themes at 1280 by 800

## Resolution

### Verification note

Verified 2026-11-29 (EPIC-073, batch A): visual check at 1280 by 800 in light and dark (`--screenshot`); all criteria hold. APCA suite `tests/appearance_apca.rs` passes 6 of 6; `tests/text_button_tooltips.rs` passes 2 of 2 (every text button has a hover explanation).

## Notes

### Context

EPIC-073 restyles every screen of the application. Screens already done: Home, stack page, library, rehearsal, reports, settings, help, calendar, board, diary, achievements, graph, assistant and classroom. This story covers a screen that is still in the old look.

### Design Notes

Presentation only. Colours come from palette_of or style_of; no literal font sizes.

### Dependencies

- STORY-0226 (palette tokens, done).
