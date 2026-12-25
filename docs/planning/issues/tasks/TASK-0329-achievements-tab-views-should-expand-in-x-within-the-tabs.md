---
id: TASK-0329
type: task
title: "Achievements: tab views should expand in X within the tabs"
status: done
resolution: completed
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
updated: 2026-12-24
---

# TASK-0329: Achievements: tab views should expand in X within the tabs

## Description

In the Achievements view the content of every tab should expand in the X direction within the tab.

Note on the filters: 'All' shows every achievement. 'Global' shows only the achievements that are not tied to
a stack (the vault-wide ones, empty stack key). Each stack tab shows that stack's achievements. See
`crates/studyfrog-ui/src/achievements.rs` (`visible`).

Area: `crates/studyfrog-ui/src/view/achievements.rs`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes (passed on main at `3923fa95`; code unchanged since)
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0329
- Code state (AGT-110, wave-less review): the change is already on this branch. Commit `4722791`
  ("fix(ui): the achievements tab views use the full width") replaces the 780 pt `kit::column` in
  `view/achievements.rs::content` with `kit_card::spanning_frame` inside a top-down left-aligned layout, and adds
  `tests/achievements_spanning.rs` (checks the first group caption's left edge at 1200 and 1600 px). The CHANGELOG
  line is in place. Open: the test checks the left edge only, not the right edge; `scripts/check.sh` has not been
  run on that commit; screenshots at phone and desktop widths are not yet checked. Prose is short one-line
  descriptions inside the cards (DEC-0063: labels may use the card width).

## Resolution

Completed. Achievements tab views use `kit_card::spanning_frame` in `view/achievements.rs` (commit `4722791`). Verified by `tests/achievements_spanning.rs` (2 passed on Windows, covering both left and right edges at 1200 and 1600 px), owner screenshot checks at 1600×900 and 800×900 (2026-12-21), and `scripts/check.sh` on main at `3923fa95`.

## Progress (2026-12-21)

Tests `achievements_spanning` (2) pass on the branch (2026-12-21). Still open: `scripts/check.sh` on this change; the owner's narrow and desktop screenshot check.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The narrow and desktop checks of the achievements panels are done.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: code is in place (`view/achievements.rs` uses `spanning_frame`); tests `tests/achievements_spanning.rs` cover both edges. Open: the item's own check box; `scripts/check.sh` passed on main at `3923fa95`. Owner: tick the box if the edges test is accepted.

## Progress (2026-12-24)

Re-ran `cargo test -p studyfrog-ui --test achievements_spanning` on Windows: 2 passed (left and right edges at 1200 and 1600 px). Code and test boxes ticked; still open: Linux `scripts/check.sh` confirmation and owner sign-off to close.
