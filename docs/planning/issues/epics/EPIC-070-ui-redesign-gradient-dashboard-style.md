---
id: EPIC-070
type: epic
title: "UI redesign in the style of the owner's reference dashboards (gradients, card grids, stat rings, light and dark)"
status: done
resolution: completed
priority: medium
milestone: MS-017
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [dc84c450, ceb0cf62, f0879b54, a16ab0d1, 11bde1f8, d97f7e40, 78c4ab08, b43de6f6, 33c504c2, ef9a1359, 1c91f9f6, c48dd40d]
pull_requests: []
labels: [m14, ui, docs]
created: 2026-11-25
updated: 2026-11-29
---

# EPIC-070: UI redesign in the style of the owner's reference dashboards (gradients, card grids, stat rings, light and dark)

## Summary

The owner wants the application to look like the reference dashboards: a left navigation rail, a hero card with an
image or gradient, lists of cards with avatars and ratings, a ring for statistics, and a highlighted card column on the
right. The current design is the calm UI (`docs/specs/ui-calm.md`, `docs/specs/ui-colour-and-type.md`), accepted by the
owner for 0.3.1 and later. This epic changes the look, not the behaviour of the screens.

Define the new visual system (card, sidebar, hero, ring, badge, avatar and gradient tokens) in the theme module, then
apply it screen by screen. Each screen keeps its function, its keyboard use and its control protocol commands.

## Acceptance criteria

- [x] Reference designs are the visual target, as described above
- [x] Light and dark appearances both work through the existing setting
- [x] Colour from palette tokens only; contrast per EPIC-036
- [x] Gradients are decorative; no body text on a gradient that fails the contrast criteria
- [x] Desktop only: no layout for other devices is built

## Resolution

### Decisions (owner, 2026-11-25)

- Scope: Home and the stack page first; library, rehearsal and reports follow in later stories.
- Themes: light and dark, through the existing appearance setting.
- Direction: extend `docs/specs/ui-calm.md` (keep its spacing, reading width and fewer-items rules) and add the new card, gradient and ring styles on top.

## Notes

### Design Notes

- The references are dashboards; StudyFrog screens are library, stack pages, Home, rehearsal and reports. The mapping of
  references to screens is an open question.
- Images in the references are other people's artwork; they are not copied into the app. Only the layout and the style
  are taken.

### Dependencies

- EPIC-027 (appearance), EPIC-036 (contrast and colour), `docs/specs/ui-calm.md` (current direction, to be revised by
  the owner's decision).

### Open Questions

None. The scope and direction questions above are decided.
