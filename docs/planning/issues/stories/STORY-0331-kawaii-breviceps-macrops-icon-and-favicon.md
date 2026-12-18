---
id: STORY-0331
type: story
title: "Redesign the StudyFrog icon and favicon as a kawaii desert rain frog"
status: backlog
resolution: null
priority: medium
epic: EPIC-047
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0146]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [brand, ui]
created: 2026-12-17
updated: 2026-12-17
---

# STORY-0331: Redesign the StudyFrog icon and favicon as a kawaii desert rain frog

## User story

As a learner and as the owner, I want the StudyFrog icon and favicon redrawn in a kawaii style as a desert rain frog
(*Breviceps macrops*), so that the brand reads as friendly and recognisable at every size, from the browser tab to the
app icon.

## Acceptance criteria

- [ ] Given the redesigned mascot, when it is drawn, then it shows a *Breviceps macrops* (round stout body, small
      limbs, large round eyes with catchlights) in a kawaii style: soft shapes, rounded outlines and a gentle expression.
- [ ] Given the navbar brand icon, when it renders at 24x24, then it replaces the STORY-0146 mascot and stays legible
      in both the light and the dark theme.
- [ ] Given the favicon, when it is shown in a browser tab or a task switcher, then it is legible at 16x16 and 32x32
      and has a matching 48x48 and larger variant for the app icon.
- [ ] Given the redesign, when the icon is scaled up, then it stays sharp: the source is a vector, and the rasters are
      generated from it.
- [ ] The palette follows the OKLCH theme colours, and the icon is checked against the contrast of the navbar in both
      themes.
- [ ] The owner has approved the final artwork before it is merged (DEC-0065).

## Notes

### Context

STORY-0146 replaced the old green circles in the navbar with a stylised *Breviceps macrops* in epaint shapes (done).
This story redraws that mascot in a kawaii style and extends it to the favicon and the app icon, which STORY-0146 did
not cover. Style brief from the owner: a kawaii desert rain frog.

### Design Notes

- Start from the existing navbar drawing and the icon sources. Locate the current favicon and app icon files during the
  work; this note does not name them.
- Keep the mascot recognisable at 16 px: simplify the eyes and the mouth for small sizes rather than shrinking detail.
- Guardrails: no inherent `impl` blocks, files at most 150 lines, and a `///` doc comment for every new top-level item.

### Dependencies

- EPIC-047 (Brand mascot icon and consolidated navigation UX).
- STORY-0146 (the navbar mascot this story replaces).

### Open Questions

- Which formats the favicon and app icon must ship in (for example ICO, PNG sizes, SVG) for each platform.
- Whether the mascot may be placed on a coloured background in the app icon.
