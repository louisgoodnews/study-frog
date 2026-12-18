# DEC-0075: Explain the Achievements filter tabs with a line above them

- **Status:** accepted
- **Date:** 2026-12-18
- **Decided by:** owner, from the STORY-0319 options (AGT-112 research)
- **Items affected:** STORY-0319
- **ADR:** none

## Question

DEC-0067 renamed "Global" to "Vault-wide" and left the screen without a caption, to add one only if "All" stayed
unclear. The story asks that a user can tell what each tab shows without hovering, and that the labels and the
explanation are translatable.

## Decision

Add one line of explanation above the filter tabs, from the catalogue key `achievements-filter-explain`:
"All shows every achievement. Vault-wide shows those outside any stack. A stack tab shows that stack's achievements."
The line sits above the tabs, not below them, because a vault with many stacks fills the screen with tabs and would
push a line below them out of view. The tab labels and their hover texts also move to catalogue keys
(`achievements-filter-*`). The vocabulary is unchanged from DEC-0067.

## Consequences

- The `Filter` enum, the `visible` filter logic and the `achievements filter global` control word are unchanged.
- The tabs are drawn by `crates/studyfrog-ui/src/view/achievements_filter.rs`; the screen keeps its header and list.
- The English strings live in `crates/studyfrog-i18n/locales/en/achievements.ftl`. Other languages wait for EPIC-087.
