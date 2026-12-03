---
id: EPIC-073
type: epic
title: "Whole-app redesign with a new theme: a new palette, applied to every screen"
status: done
resolution: completed
priority: medium
milestone: MS-017
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e866dbec, 7f3d67d6, c9719383, 4ca7e1cc, bfd21b56, ec280462, a060682b, de589161, 16c8eaea, 01b9a1a3, 8940ee2e, f355a730, 966eebdb, 4a8be8ec, ac9b4b8c, 7d1f7b9e, 32d5404d, c7bfc8e5, a75447d6, 8aa97e15, df4b0ae0, 87bfa48e, 7baefe35, 0be9aeff, a158e1d0, c48dd40d, b9c33d4b, 531585f3, 5bbd882c, 5435e811, 07028fa0]
pull_requests: []
labels: [m14, ui, docs]
created: 2026-11-25
updated: 2026-11-29
---

# EPIC-073: Whole-app redesign with a new theme: a new palette, applied to every screen

## Summary

The owner asked for a whole-app redesign with a new theme (2026-11-25). EPIC-036 calibrated the current palette in
OKLCH and verified it against APCA. A new theme replaces those values, so the contrast tests of EPIC-036 must hold for
the new ones.

Two steps: define the new palette in the theme tokens (after the owner chooses the colours), then apply the redesign to
every remaining screen (Settings, Help, Calendar, Board, Diary, Achievements, Graph, Assistant, Classroom, and the
exam screens).

## Acceptance criteria

- [x] New palette defined in the theme tokens for both themes
- [x] APCA contrast tests pass for the new palette
- [x] Every screen uses the redesign components
- [x] The owner has chosen the palette colours (confirmed by the owner on 2026-11-29)

## Resolution

### Decisions (owner, 2026-11-25)

- Direction: violet to pink as the identity. Violet is the default accent, pink the secondary gradient stop; the other accents stay selectable.
- Accents: keep all six (blue, green, purple, orange, pink, teal); users keep their accent setting.

## Notes

### Design Notes

- Colour values are not chosen here. Open question below.
- The redesign components are in `view/gradient_panel.rs`, `view/home_hero.rs` (card) and `theme/style.rs`.

### Dependencies

- EPIC-036 (contrast), EPIC-070 (redesign components), EPIC-027 (appearance).

### Open Questions

- Exact OKLCH values for the new default violet, the pink stop and the neutrals (to be proposed and checked against the APCA tests in the test phase).
