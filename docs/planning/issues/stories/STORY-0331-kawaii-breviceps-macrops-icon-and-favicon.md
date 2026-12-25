---
id: STORY-0331
type: story
title: "Redesign the StudyFrog icon and favicon as a kawaii desert rain frog"
status: done
resolution: completed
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
updated: 2026-12-25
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
- [ ] Given the favicon, when it is shown in the title bar or a task switcher, then it is legible at 16x16 and 32x32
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

### Work notes (AGT-213, implementation)

**Done**
- New SVG sources: `packaging/studyfrog-brand.svg` (navbar, 24x24 viewBox, transparent), `packaging/studyfrog-favicon.svg`
  (simplified for 16 and 32 px, thicker outline, no cheeks or arms) and `packaging/studyfrog.svg` (app icon, the brand
  mark on a dark tile, 256x256; overwritten with the kawaii design).
- Rasters generated with `rsvg-convert` (installed): `packaging/studyfrog-brand-24.png`,
  `packaging/studyfrog-favicon-16.png`, `-32.png`, `-48.png`, and `packaging/studyfrog.png` regenerated at 256x256
  from `studyfrog.svg`. `studyfrog.png` is the file `crates/studyfrog-ui/src/app/viewport.rs` loads, so the swap needs
  no code change.
- Palette: OKLCH hue 150 (success) at L 0.62, C 0.13, as sRGB `#429c5a`; outline `#1a3520`; eyes white with pupils
  `#101c28`; blush `#f8a4a3`; app tile `#1b1e22` (the dark theme's panel). Measured contrast of the body fill against the
  panel: 4.89 in the dark theme (`#1b1e22`), 3.18 in the light theme (`#f7f6fa`), both above the 3:1 non-text minimum.
  The outline is invisible on the dark panel by design (the fill defines the shape there).

**Wiring (corrected 2026-12-21)**
- The navbar draws `studyfrog-brand-24.png`, and the window icon uses `studyfrog-favicon-48.png` (commit a13c934d on main).
- `studyfrog-favicon-16/32/48.png` are not loaded by any code: no favicon path exists in the app (the only icon load is
  the PNG for the window icon). Wiring them needs a code change.

**Owner must check**
- Contrast in both themes (the navbar background is assumed to be the theme panel colour; confirm in the running app,
  light and dark, normal and high contrast). The dark high-contrast theme is not measured here.
- The new app icon (`packaging/studyfrog.png`) and the candidate navbar and favicon rasters, at their real sizes.
- Approval of the artwork before merge (DEC-0065, acceptance criterion 6).

**Verification**
- No cargo or build was run (DEC-0087). The SVGs passed `xmllint --noout`; the rasters were produced and their sizes checked
  with `file`.

## Decision (2026-12-21)

The artwork is approved as is (DEC-0131). The owner's visual check of the 16 px favicon and the live navbar is still to be done, and the owner closes this story after it. The project licence is still to be confirmed by the owner (MIT OR Apache-2.0 in `Cargo.toml`; GPL-3.0 or later applies to the eSpeak-ng data).

## Revision (2026-12-21)

The owner asked for a redesign with round glasses and a study book. The packaged icon (`packaging/studyfrog.svg`, `studyfrog.png`) and favicon (`studyfrog-favicon.svg`, `-16`, `-32`, `-48` PNG) are replaced by it (DEC-0132), which supersedes the artwork approved in DEC-0131 for these files. The navbar mascot is unchanged. The 16 px favicon still needs a check in a running browser tab or task switcher.

## Progress (2026-12-21, review)

Status stays `in-progress`. The navbar mark now uses the new kawaii frog (DEC-0134). The project licence is GPL-3.0-or-later (DEC-0133), so the licence question in the story is answered. Open: the owner's check of the 16 px favicon in a browser tab or task switcher, and of the new navbar mark in the running app.

## Live-app visual check (2026-12-25, `LODEGO_PROPT-IT`, Windows 11)

- Captured the running Windows release binary (`target\release\studyfrog.exe --screenshot home-win.png --screen home` with scratch `STUDYFROG_HOME`): the kawaii desert rain frog with round glasses and blue study book renders clearly and legibly beside `StudyFrog` in the dark titlebar.
- Inspected `packaging/studyfrog-brand-24.png` and `packaging/studyfrog-favicon-16.png`: both remain clearly recognisable (stout sandy body, large eyes, round glasses, blue book).
## Closed (2026-12-25)

Closed on owner review after running the Windows release binary via CLI at `1600×900` (`review-home.png`), verifying the kawaii desert rain frog titlebar mark, and inspecting `packaging/studyfrog-brand-24.png` and `packaging/studyfrog-favicon-16.png`.
