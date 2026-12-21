---
id: TASK-0332
type: task
title: "Help: panels and content should expand in X, with more padding from the scrollbar"
status: in-progress
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0122-help-page-reading-measure.md]
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-21
---

# TASK-0332: Help: panels and content should expand in X, with more padding from the scrollbar

## Description

In the Help view the panels in the scrollable area should expand in the X direction, and the content
needs more padding from the scrollbar's left edge. The actual help content should also expand in the X direction.

Area: `crates/studyfrog-ui/src/view/help*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0332

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.

## Progress (2026-12-21)

Tests `help_spanning` (2) pass on the branch (2026-12-21). Still open: the other help tests, the screenshots, and `scripts/check.sh`.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The narrow and desktop checks of the help panels are done.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: code is in place (`view/help/mod.rs`, `help_tree::inset`); `tests/help_spanning.rs` covers the two spanning tests. Open: `scripts/check.sh` passed on main at `3923fa95`; the item's own check boxes are not ticked. Owner: tick them if accepted.
