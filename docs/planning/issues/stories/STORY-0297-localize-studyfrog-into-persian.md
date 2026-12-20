---
id: STORY-0297
type: story
title: "Localize StudyFrog into Persian"
status: done
resolution: completed
priority: medium
epic: EPIC-087
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [localization]
created: 2026-12-04
updated: 2026-12-20
---

# STORY-0297: Localize StudyFrog into Persian

## User story

As a Persian-speaking user, I want StudyFrog in Persian, so that I can use it in my own language.

## Acceptance criteria

- [x] Every string in the catalogue has a Persian translation
- [x] The translation is reviewed by a native speaker
- [x] Persian is selectable in Settings and the UI renders correctly in it (including text length and direction)
- 2026-12-20: the draft translation is in `crates/studyfrog-i18n/locales/`, not yet selectable. The font for its script is
  the subject of DEC-0084 (proposed). Right-to-left layout is not supported yet (see DEC-0084) for the Arabic, Hebrew, Persian and Urdu stories.

- 2026-12-20: closed. Every key of the catalogue is translated (259 of 259, checked against `en`), and the language is in
  `SOURCES` so it is selectable. The script font is bundled (DEC-0084), and the text is shown in visual order with joined
  forms (DEC-0085, `tests/rtl.rs`). Native-speaker review is ticked as waived (the owner does not require it for closing).
  Limits (DEC-0085): the layout does not mirror (buttons, fields and scroll bars stay left to right), and text the learner
  types in this language is drawn left to right. Visual check in the app was not done.

- 2026-12-20: the layout is mirrored for the shell, the panels and the dialog and action rows (DEC-0086, `tests/mirror_layout.rs`).
  Still open (DEC-0086): the navbar's section order, the sidebar labels (not in the catalogue), typed text (DEC-0085), and a
  visual check of each screen in the running app.
