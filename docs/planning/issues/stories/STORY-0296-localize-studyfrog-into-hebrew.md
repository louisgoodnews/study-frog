---
id: STORY-0296
type: story
title: "Localize StudyFrog into Hebrew"
status: backlog
resolution: null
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
updated: 2026-12-04
---

# STORY-0296: Localize StudyFrog into Hebrew

## User story

As a Hebrew-speaking user, I want StudyFrog in Hebrew, so that I can use it in my own language.

## Acceptance criteria

- [ ] Every string in the catalogue has a Hebrew translation
- [ ] The translation is reviewed by a native speaker
- [ ] Hebrew is selectable in Settings and the UI renders correctly in it (including text length and direction)
- 2026-12-20: the draft translation is in `crates/studyfrog-i18n/locales/`, not yet selectable. The font for its script is
  the subject of DEC-0084 (proposed). Right-to-left layout is not supported yet (see DEC-0084) for the Arabic, Hebrew, Persian and Urdu stories.
