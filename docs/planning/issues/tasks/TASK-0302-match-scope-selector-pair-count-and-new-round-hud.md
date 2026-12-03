---
id: TASK-0302
type: task
title: "Match mode scope selector, pair-count picker, and Restart vs New Round HUD"
status: done
resolution: completed
priority: medium
story: STORY-0245
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 68405e1e]
pull_requests: []
labels: [m14, ui]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0302: Match mode scope selector, pair-count picker, and Restart vs New Round HUD

## Description

Part of `STORY-0245`. Gives users control over what they drill in Match mode and lets them deal fresh rounds without leaving the screen.

Add scope, filter, and pair-count controls to `crates/studyfrog-ui/src/view/match_grid.rs` (splitting helper modules as needed to stay $\le 250$ LOC), wire `New round` alongside `Restart`, and correct the `Exit` tooltip.

## Definition of done

- [x] Match HUD/setup bar lets the user select Entire vault or a specific stack, filter (All, Due first, Least familiar), and pair count (4, 6, 8 pairs)
- [x] Restart reshuffles the current round while New round deals a fresh subset of pairs from the deck
- [x] The Exit button tooltip accurately reads `"Leaves Match mode."` instead of `"Quits the app."`

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Use `palette_of(ui)` tokens and accessible `WidgetInfo` labels on all controls.

### Dependencies

- `STORY-0245`, `TASK-0301`
