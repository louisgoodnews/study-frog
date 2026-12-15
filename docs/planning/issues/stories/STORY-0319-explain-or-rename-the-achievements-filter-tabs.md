---
id: STORY-0319
type: story
title: "Explain or rename the Achievements filter tabs (All, Global, stack tabs)"
status: in-progress
resolution: null
priority: medium
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0329]
duplicate_of: null
references: [crates/studyfrog-ui/src/view/achievements.rs, crates/studyfrog-ui/src/achievements.rs]
commits: []
pull_requests: []
labels: [ui, achievements]
created: 2026-12-04
updated: 2026-12-04
---

# STORY-0319: Explain or rename the Achievements filter tabs (All, Global, stack tabs)

## User story

As a user looking at the Achievements view, I want the filter tabs to be clear, so that I can tell what
'All' and 'Global' show without guessing.

## Current behaviour

- 'All' shows every achievement.
- 'Global' shows only achievements with no stack key (the vault-wide ones).
- Each stack tab shows that stack's achievements.

The names do not say this, and the only explanation is a hover tooltip on each tab.

## Options to decide between

1. Rename 'Global' to a clearer label (for example 'Vault-wide' or 'Not in a stack').
2. Add an info panel above the tabs that explains each tab in one or two sentences.
3. Both: a clearer name and a short info panel.

## Acceptance criteria

- [ ] The chosen option is recorded in `docs/decisions/` if it changes the vocabulary used in the UI
- [ ] A user can tell what each tab shows without hovering
- [ ] The tab labels and the info text are translatable (see EPIC-087)
- [ ] The filter behaviour in `achievements.rs` (`visible`) is unchanged unless the decision says otherwise
