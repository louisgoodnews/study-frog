# DEC-0085: Right-to-left text by visual order and joined Arabic forms, not by a layout mirror

- **Status:** accepted (2026-12-20: the owner said "Yes" to starting right-to-left support)
- **Date:** 2026-12-20
- **Decided by:** the owner (chat, "Yes"); the approach is the agent's recommendation
- **Items affected:** STORY-0295 (Arabic), STORY-0296 (Hebrew), STORY-0297 (Persian), STORY-0300 (Urdu), DEC-0084
- **ADR:** none

## Question

`epaint` 0.37 shapes text with `harfrust` but draws it left to right and has no bidirectional support (its code says
"TODO heed bidi characters"). Arabic letters need their joined forms, and Hebrew, Arabic, Persian and Urdu need their
runs in visual order. How is that done, without a fork of `epaint`?

## Options

1. **Patch `epaint` for right-to-left shaping and layout.** Exact, but a fork of a large dependency, and every label
   and widget would need a direction. Too large for this step.
2. **Transform the text at lookup, then draw it as usual (chosen).** Right-to-left languages get their Arabic letters
   replaced by contextual presentation forms, then the bidirectional algorithm puts each run in visual order. Labels
   read correctly; `epaint` draws the result unchanged.
3. **Wait for egui to add bidi.** No date, and the other languages are waiting.

## Decision

Option 2, in `crates/studyfrog-i18n`:

- `src/visual.rs`: `visual(text)` joins and reorders; `is_rtl(language)` is true for `ar`, `he`, `fa` and `ur`. The
  catalogue flags each bundle (`Catalogue.rtl`), and `lookup` returns visual text for a flagged language, after the
  placeholders are filled, so values that are left to right stay left to right inside a right-to-left line.
- `src/shape/`: the joining. `table.rs` holds the 76 Arabic letters with their forms, generated from the Unicode
  character names (`ARABIC LETTER … FORM`) and checked against the bundled Noto Sans Arabic. `mod.rs` chooses the form
  from the neighbours (combining marks are skipped) and makes the four lam-alef ligatures.
- The bidirectional algorithm is the `unicode-bidi` crate (0.3, already in the lockfile through `idna`). Bidi is a hard
  general problem, so it is bought, not built. The joining is built here: it is small, table-driven and tested against
  the font.

## Limits (not solved by this decision)

- **Layout is still left to right.** The order of buttons, the alignment of fields and the side of the scroll bar do not
  mirror. The text reads right to left; the screen as a whole does not.
- **Typed text is not transformed.** A learner's own Arabic or Hebrew card text is stored in logical order and drawn
  left to right, so it reads wrongly. Only catalogue text is transformed.
- **Urdu uses Naskh forms.** Noto Sans Arabic does not draw the Nastaliq style Urdu is usually written in.
- **Wrapping** works on the visual text, so a long line breaks in visual order.

## Verification

`crates/studyfrog-i18n/tests/rtl.rs`: joined forms of `سلام` (`FEB3 FEFC FEE1`, reversed for display), a Hebrew word
reversed (`שלום` to `םולש`), a mixed line (`Hello שלום` to `םולש Hello`), the flag of each language, and a lookup in
Arabic against English. `tests/script_fonts.rs` lays out an Arabic presentation-form sample in the window.

## Consequences

- Arabic, Hebrew, Persian and Urdu are selectable (`SOURCES`). Their stories close with the layout and typed-text limits
  written in them.
- The layout mirror and typed-text direction need their own stories before the right-to-left experience is complete.
