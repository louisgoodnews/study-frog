---
id: STORY-0303
type: story
title: "Localize StudyFrog into Japanese"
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

# STORY-0303: Localize StudyFrog into Japanese

## User story

As a Japanese-speaking user, I want StudyFrog in Japanese, so that I can use it in my own language.

## Acceptance criteria

- [ ] Every string in the catalogue has a Japanese translation
- [ ] The translation is reviewed by a native speaker
- [ ] Japanese is selectable in Settings and the UI renders correctly in it (including text length and direction)
- 2026-12-20: the draft translation is in `crates/studyfrog-i18n/locales/`, not yet selectable. The font for its script is
  the subject of DEC-0084 (proposed). Right-to-left layout is not supported yet (see DEC-0084) for the Arabic, Hebrew, Persian and Urdu stories.
