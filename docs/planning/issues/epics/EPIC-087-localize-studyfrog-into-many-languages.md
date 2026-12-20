---
id: EPIC-087
type: epic
title: "Localize StudyFrog into many languages"
status: backlog
resolution: null
priority: medium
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

# EPIC-087: Localize StudyFrog into many languages

## Summary

Make StudyFrog available in as many languages as possible. English is the source language. Each language
has its own story, so each can be translated, reviewed and released on its own.

## Acceptance criteria

- [ ] All user-visible strings come from a translation catalogue, not hard-coded text
- [ ] Each language story is done (translation reviewed, selectable in Settings)

## Resolution

When closed: what was delivered. When dropped: why.

## Notes

Languages are listed in their stories (STORY-0274 onward). The string catalogue format is a decision to record
in `docs/decisions/` before the first translation story starts.

### Draft-review markers (AGT-255, 2026-12-20)

- Marker: the header line `# Draft translation (<tag>), not yet reviewed by a native speaker. Source: locales/en/<file>.ftl.`
  on each non-English `.ftl` file. A native review removes it from a file once that file is checked.
- 44 non-English languages, 9 files each (396 files). All 396 now carry the marker. 58 files were marked in this change
  (the marker line was added above the existing header, no translated text changed). 338 already had it, including
  `bn`, `fa` and `hi` `wizard-pull.ftl`, which keep their own wording.
- Unreviewed: all 44 languages (none has a native review). `python3 scripts/i18n/draft_status.py` reports 15,048 draft
  keys in total, per language.
- `STRICT_MISSING` stays `False` in `scripts/i18n/check_catalogue.py`; the owner changes it when this epic closes.
