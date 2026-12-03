---
id: STORY-0226
type: story
title: "Violet to pink palette tokens for light and dark, all six accents kept"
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
commits: [4ca7e1cc, bfd21b56, 01b9a1a3, ac9b4b8c, 7d1f7b9e, b9c33d4b]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0226: Violet to pink palette tokens for light and dark, all six accents kept

## User story

Replace the palette values in crates/studyfrog-ui/src/theme_tokens.rs with the violet-to-pink identity: violet as the default accent, pink as the secondary, neutral surfaces tinted towards lavender in light and deep blue-grey in dark. Keep the OKLCH structure, the six accents and the high-contrast variant. Values are unverified until the test phase.

## Acceptance criteria

- [x] The palette values for light and dark, default violet accent and pink secondary, are defined in theme_tokens.rs
- [x] The six accent choices remain, each with the same lightness and chroma rule as before
- [x] The gradient pair used by theme/style.rs is violet to pink
- [x] The APCA tests of tests/appearance_apca.rs are the acceptance check, to be run in the test phase

## Resolution

### Verification note

Verified 2026-11-25: palette values in theme_tokens.rs; six accents with one lightness and chroma (test accents_and_status_colours_share_one_lightness_and_chroma); gradient violet to pink (accent start, ALT_HUE 325 stop); appearance_apca passes 6 of 6 tests. The default accent is violet (Purple), as decided in EPIC-073.

## Notes

### Context

EPIC-073 (whole-app redesign with a new theme, violet to pink as the identity, all six accents kept; decided 2026-11-25).

### Design Notes

Colours come from palette_of / style_of, never literals. Contrast targets are those of tests/appearance_apca.rs (APCA, EPIC-036).
