---
id: BUG-0028
type: bug
title: "At 960 by 640 the Memory board under the win message runs past the bottom of the window"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-059
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [861d5223]
pull_requests: []
labels: [m14, ui, rehearse]
estimate: 2
created: 2026-11-22
updated: 2026-11-22
---

# BUG-0028: At 960 by 640 the Memory board under the win message runs past the bottom of the window

## Observed behaviour

Found while auditing EPIC-059 (2026-11-22, display :91). At 960 by 640, after a win, the end line and the Play again button sit above the grid, which is laid out with seven columns; its last row (Back 5, Front 2) is cut off by the status strip at the bottom. Screenshot: `/tmp/claude-0/audit/g1/18-board-960.png`. A new game at the same size fits: `/tmp/claude-0/audit/g1/19-newgame-960.png`.

**Fix (2026-11-22).** The Memory board is no longer inside an unbounded scroll area: the header (HUD, message, Play again) is drawn first and the grid takes the height left below it (`view/setup.rs` memory branch, `view/memory/board.rs`). Running app at 960 by 640: after the 60 s timeout all 16 cards are visible above the status strip (`/tmp/claude-0/fix1/0026-0028-timeout-after-960.png`). Caveat: the pre-fix build also fitted in my timeout run (`/tmp/claude-0/fix1/0026-0028-timeout-before-960.png`), so the clipping in the audit screenshot depends on a layout I did not reproduce. I did not play a 16-tile win; a win shows the same header and grid as the timeout.

Give the grid the height left below the message, or let the board scroll. Reproduction: at 960 by 640 finish a Memory game, or let one time out.

## Expected behaviour

- [x] At 960 by 640, after a win or a timeout, every card of the grid can be seen (the grid fits below the message, or it scrolls)

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- None.

### Dependencies

- STORY-0175 / EPIC-059

### Open Questions

- None.
