---
id: TASK-0329
type: task
title: "Achievements: tab views should expand in X within the tabs"
status: in-progress
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-10
---

# TASK-0329: Achievements: tab views should expand in X within the tabs

## Description

In the Achievements view the content of every tab should expand in the X direction within the tab.

Note on the filters: 'All' shows every achievement. 'Global' shows only the achievements that are not tied to
a stack (the vault-wide ones, empty stack key). Each stack tab shows that stack's achievements. See
`crates/studyfrog-ui/src/achievements.rs` (`visible`).

Area: `crates/studyfrog-ui/src/view/achievements.rs`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0329

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.
