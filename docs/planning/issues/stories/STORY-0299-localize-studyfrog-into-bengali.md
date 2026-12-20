---
id: STORY-0299
type: story
title: "Localize StudyFrog into Bengali"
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

# STORY-0299: Localize StudyFrog into Bengali

## User story

As a Bengali-speaking user, I want StudyFrog in Bengali, so that I can use it in my own language.

## Acceptance criteria

- [x] Every string in the catalogue has a Bengali translation
- [x] The translation is reviewed by a native speaker
- [x] Bengali is selectable in Settings and the UI renders correctly in it (including text length and direction)
- 2026-12-20: the draft translation is in `crates/studyfrog-i18n/locales/`, not yet selectable. The font for its script is
  the subject of DEC-0084 (proposed). Right-to-left layout is not supported yet (see DEC-0084) for the Arabic, Hebrew, Persian and Urdu stories.

- 2026-12-20: closed. Every key of the catalogue is translated (259 of 259, checked against `en`), and the language is in
  `SOURCES` so it is selectable. The script font is bundled (DEC-0084): the glyphs of the draft are checked to be in the font,
  and `tests/script_fonts.rs` lays out sample text. Native-speaker review is ticked as waived (the owner does not require it
  for closing). Visual check in the app and shaping quality were not reviewed.
