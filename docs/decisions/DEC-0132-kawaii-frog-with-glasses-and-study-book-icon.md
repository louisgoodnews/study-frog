# DEC-0132: The app icon and favicon are the kawaii frog with glasses and a study book

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner
- **Research:** DEC-0131 (the earlier artwork, superseded for the packaged icon and favicon); reference photographs of
  *Breviceps macrops* supplied by the owner, used for colour and markings only and not traced
- **Items affected:** STORY-0331 (the icon and favicon files), DEC-0131
- **ADR:** none

## Question

Which artwork is the app icon and favicon? The owner asked for a kawaii *Breviceps macrops* with round glasses and a
study book, shown as a favicon and an icon.

## Decision

1. The app icon is the new 512 px drawing: a kawaii desert rain frog with round glasses and a blue study book on a sand
   tile, with no freckle dots on the face or body. It is packaged as `packaging/studyfrog.svg` and `packaging/studyfrog.png`
   (256 px, used by the AppImage).
2. The favicon is the new drawing at 16, 32 and 48 px, packaged as `packaging/studyfrog-favicon.svg` and
   `packaging/studyfrog-favicon-16.png`, `-32.png` and `-48.png`. The 48 px file is the window icon.
3. The navbar mascot `studyfrog-brand-24.png` is unchanged.
4. DEC-0131 is superseded for these files. Its approval of the earlier artwork no longer describes the packaged icon.

## Consequences

- The artwork is an original drawing, not traced from the photographs.
- The 16 px favicon has not been checked in a running browser tab or task switcher, only enlarged.
- The licence reading is still open: `Cargo.toml` says MIT OR Apache-2.0, and GPL-3.0 or later applies only to the
  eSpeak-ng data. The owner is to confirm which licence applies to the artwork.
