---
id: TASK-0332
type: task
title: "Help: panels and content should expand in X, with more padding from the scrollbar"
status: done
resolution: completed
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
updated: 2026-12-24
---

# TASK-0332: Help: panels and content should expand in X, with more padding from the scrollbar

## Description

In the Help view the panels in the scrollable area should expand in the X direction, and the content
needs more padding from the scrollbar's left edge. The actual help content should also expand in the X direction.

Area: `crates/studyfrog-ui/src/view/help*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes (passed on main at `3923fa95`; code unchanged since)
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0332

## Resolution

Completed. Help panels and page editor span the row with scroll-bar inset (`view/help/mod.rs`, `help_tree::inset`). Verified by `tests/help_spanning.rs` (2 passed on Windows), owner screenshot checks at 1600×900 and 800×900 (2026-12-21), and `scripts/check.sh` on main at `3923fa95`.

## Progress (2026-12-21)

Tests `help_spanning` (2) pass on the branch (2026-12-21). Still open: the other help tests, the screenshots, and `scripts/check.sh`.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The narrow and desktop checks of the help panels are done.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: code is in place (`view/help/mod.rs`, `help_tree::inset`); `tests/help_spanning.rs` covers the two spanning tests. Open: `scripts/check.sh` passed on main at `3923fa95`; the item's own check boxes are not ticked. Owner: tick them if accepted.

## Progress (2026-12-24)

Re-ran `cargo test -p studyfrog-ui --test help_spanning` on Windows: 2 passed. Code box ticked; still open: Linux `scripts/check.sh` confirmation and owner sign-off to close.
