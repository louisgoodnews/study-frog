---
id: STORY-0245
type: story
title: "Match mode scope picker, playable responsive tile grid, and empty state"
status: done
resolution: completed
priority: medium
epic: EPIC-075
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 68405e1e]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0245: Match mode scope picker, playable responsive tile grid, and empty state

## User story

Upgrade the Match screen (`crates/studyfrog-ui/src/view/match_grid.rs`, `match_victory.rs`, `match_ui.rs`):
- Compact scope, filter, and pair-count controls in the Match header.
- Distinct **Restart** and **New round** actions plus corrected **Exit** tooltip.
- Responsive centered grid with bounded wrapping/truncation and hover tooltips for long card text.
- Clear empty state when the selected scope has fewer than 2 valid cards/questions.

## Acceptance criteria

- [x] Users can pick Match mode scope (entire vault or specific stacks), filter (All, Due first, Least familiar), and pair count (4, 6, 8 pairs)
- [x] The HUD distinguishes Restart (reshuffle current round) from New round (deal fresh pairs) and fixes the Exit button tooltip
- [x] The tile grid fills and centers within the viewport cleanly, wraps or truncates long card text inside tile bounds with full-text hover preview, and shows an honest empty state when fewer than 2 valid pairs exist
- [x] Headless UI tests verify scope switching, round dealing, empty state, and accessible widget names

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Even once real vault cards are loaded (`STORY-0244`), Match mode needs scope selection, fresh-round dealing, readable tile sizing for real flashcard text, and a clear empty state instead of silent biology fallback.

### Design Notes

- Use only `palette_of(ui)` / `style_of` tokens and keep every file $\le 250$ LOC (Invariant P6).

### Dependencies

- `EPIC-075`, `STORY-0244`
- Child tasks: `TASK-0302`, `TASK-0303`, `TASK-0304`
