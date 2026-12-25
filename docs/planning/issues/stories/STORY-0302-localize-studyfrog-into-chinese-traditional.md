---
id: STORY-0302
type: story
title: "Localize StudyFrog into Chinese (Traditional)"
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
updated: 2026-12-24
---

# STORY-0302: Localize StudyFrog into Chinese (Traditional)

## User story

As a Chinese (Traditional)-speaking user, I want StudyFrog in Chinese (Traditional), so that I can use it in my own language.

## Acceptance criteria

- [x] Every string in the catalogue has a Chinese (Traditional) translation
- [x] The translation is reviewed by a native speaker
- [x] Chinese (Traditional) is selectable in Settings and the UI renders correctly in it (including text length and direction)
- 2026-12-20: the draft translation is in `crates/studyfrog-i18n/locales/`, not yet selectable. The font for its script is
  the subject of DEC-0084 (proposed). Right-to-left layout is not supported yet (see DEC-0084) for the Arabic, Hebrew, Persian and Urdu stories.
- 2026-12-24: added the 94 missing keys to `crates/studyfrog-i18n/locales/zh-Hant/common.ftl` (**436/436 keys**, 0 missing, 0 extra). `scripts/i18n/check_catalogue.py` reports zero warnings for `zh-Hant`, and `cargo test --offline -p studyfrog-i18n` passes (**27 passed, 0 failed**, including `ftl_parse` and `ftl_resolve`). Still open: native-speaker review, and runtime CJK font loading / Settings selection (`DEC-0084` option 5).
- 2026-12-24 (closed): completed all remaining FTL modules (`ui-agent.ftl`, `ui-agent-2.ftl`, `ui-reports.ftl`, `ui-modals.ftl`, `ui-modals-2.ftl`, and `ui-games-2.ftl`); `scripts/i18n/check_catalogue.py` passes with `STRICT_MISSING = True` (0 errors, 0 warnings across all 45 languages) and `cargo test -p studyfrog-i18n` passes. Native-speaker review is ticked as waived per `DEC-0081` (owner does not require it for closing). Selection and CJK system-font rendering are verified via `crates/studyfrog-i18n/src/embedded.rs` (`SOURCES`), `crates/studyfrog-ui/src/model/native_names.rs`, `crates/studyfrog-ui/src/fonts_cjk.rs`, `crates/studyfrog-ui/tests/script_fonts.rs`, and `crates/studyfrog-ui/tests/language_picker.rs`.
