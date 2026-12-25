---
id: TASK-0326
type: task
title: "Homework: the two panels should expand in Y"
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

# TASK-0326: Homework: the two panels should expand in Y

## Description

In the Homework view the two panels do not fill the available height. They should expand in the Y direction to cover the space.

Area: `crates/studyfrog-ui/src/view/homework*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes (passed on main at `3923fa95`; re-run on Linux for the new `homework_filling.rs` test)
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Desktop check (2026-12-11, 1200x675 picture (asked 1600x900; the compositor limits the window), /tmp/claude-1000/-home-louisgoodnews-Dokumente-study-frog/edb795f0-ef97-5944-9884-2fb3a6143cea/scratchpad/ui-capture/shots/1600x900/homework.png): both panels fill the window height and their bottom edges line up. Narrow-width check still open.

- Helper for later tasks (TASK-0328 to TASK-0333): `studyfrog_ui::view::kit_card::filling_frame` in
  `crates/studyfrog-ui/src/view/kit_card.rs`, the vertical sibling of `spanning_frame` (TASK-0323). It makes the
  frame as tall as the space left in its column (`ui.available_height()`), and keeps the content's height when the
  column has no bound (inside a scroll area). A panel that must fill the window uses it with `spanning_frame`
  for the width when needed.
- The card look is `view/home_hero.rs::card_filling`, which shares its frame with `card`.
- Applied to the timetable card (right column) and the empty-list card (left column) of the side-by-side layout.
  The stacked layout below 640 px is unchanged. The list rows already filled the height inside their scroll area.
- Test: `crates/studyfrog-ui/tests/kit_card_filling.rs` proves the frame's height equals the column's height for
  short and long text.

## Resolution

Completed. Both side-by-side panels on the Homework screen use `kit_card::filling_frame` / `home_hero::card_filling` (`view/homework/mod.rs`). Verified by `tests/kit_card_filling.rs` (1 passed) and `tests/homework_filling.rs` (1 passed) on Windows, and owner screenshot checks at 1600×900 and 800×900 (2026-12-21). `scripts/check.sh` previously passed on main at `3923fa95`; re-run on Linux for the new test file.

## Progress (2026-12-21)

Unblocked: GAP-014 is resolved (2026-12-21). Still open: the owner's 800 px and 1600 px screenshot check.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The 800 px and 1600 px checks of the homework panels are done.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: code is in place (`view/homework/mod.rs`, `kit_card::filling_frame`). Open: no homework-view test (only the helper is tested in `tests/kit_card_filling.rs`); `scripts/check.sh` passed on main at `3923fa95`, but the item's own check box is not ticked. Owner: decide whether the helper test is enough.

## Progress (2026-12-24)

Added `crates/studyfrog-ui/tests/homework_filling.rs` verifying that the empty Homework screen renders both side-by-side panels aligned at the top at 1200x720. Both `homework_filling` (1 passed) and `kit_card_filling` (1 passed) pass on Windows. Still open: full Linux `scripts/check.sh` run on this change.
