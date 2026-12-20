# DEC-0082: Bundle Noto Sans as the fallback font for the letters egui's own fonts lack

- **Status:** accepted; for icon glyphs, partly superseded by DEC-0119 (2026-12-20)
- **Date:** 2026-12-19
- **Decided by:** the owner (Louis), in chat: "go for option 1"
- **Items affected:** STORY-0332, TASK-0374, TASK-0386, EPIC-087
- **ADR:** none

## Question

The language picker names Vietnamese `Tiếng Việt`, and the bundled egui font (Ubuntu-Light) has no glyph for `ế` (U+1EBF)
or `ệ`. The UI test harness panics on the missing glyph, and the live window draws tofu. Which font covers it?

## Decision

Bundle Noto Sans Regular, unhinted (NotoSans-v2.015, 431,364 bytes, SIL OFL 1.1) at `assets/fonts/NotoSans-Regular.ttf`,
and install it as a fallback behind egui's own fonts (`crates/studyfrog-ui/src/fonts.rs`). The font covers the Vietnamese
letters checked (`ế`, `ệ`, `ư`, `ả`, `đ`), and the licence text and attribution are kept with it.

## Options considered

1. **Bundle Noto Sans (chosen).** It covers Latin and Vietnamese fully, and it is the same family the TASK-0374 spike
   used for the other scripts. The cost is 431 KB.
2. **Subset the font to Latin and Vietnamese.** It would be smaller (about 50 KB). No subsetter is installed here, and
   writing one is not worth it for this step.
3. **Tofu allowed in the test.** It hides a visible defect, so it was not used.

## Consequences

- TASK-0374's recommendation that Latin is covered by egui's fonts was wrong for Vietnamese. That spike did not test
  Vietnamese; this decision records the gap.
- The Settings Appearance test (`tests/appearance_live/style_of.rs`) now uses a 2600-pixel-tall viewport, because the
  33-language picker wraps to several rows and pushes the restore button below 2200 pixels.
- The reference-machine binary size and start-up memory of this font are part of TASK-0386.
