---
id: TASK-0303
type: task
title: "Responsive centered Match tile grid with bounded text wrapping and honest empty state"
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

# TASK-0303: Responsive centered Match tile grid with bounded text wrapping and honest empty state

## Description

Part of `STORY-0245`. Real flashcard fronts and answers are often longer than 3-word biology labels and need clean clipping/wrapping and an honest empty state.

Refine tile rendering in `crates/studyfrog-ui/src/view/match_grid.rs` to scale tiles responsively, clip/ellipsize text inside each tile rect with full-text hover tooltips, and render a calm redesign empty-state card when `< 2` pairs are available.

## Definition of done

- [x] The Match tile grid adapts column/row counts cleanly for 4, 6, or 8 pairs and centers across the available viewport width
- [x] Tile text wraps cleanly inside tile bounds with ellipsis and full-text hover tooltip when truncated, never overflowing the tile border
- [x] When fewer than 2 valid pairs exist in the chosen scope, an honest empty state card explains how to add cards or switch stacks

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Keep `match_grid.rs` $\le 250$ LOC (P6).

### Dependencies

- `STORY-0245`, `TASK-0302`
