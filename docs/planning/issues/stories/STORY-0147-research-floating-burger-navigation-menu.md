---
id: STORY-0147
type: story
title: "Research and prototype floating burger navigation menu"
status: done
resolution: completed
priority: medium
epic: EPIC-047
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, ui, ux, research]
estimate: 3
created: 2026-11-10
updated: 2026-11-13
---

# STORY-0147: Research and prototype floating burger navigation menu

## User story

Conduct UX research and develop a prototype:
1. Author research report `docs/research/floating-burger-navigation.md` analyzing spatial footprint, Fitts's law target acquisition, Zen mode synergy, and keyboard accessibility.
2. Prototype a floating action button / burger trigger that opens a compact radial or popover navigation sheet with instant shortcuts.
3. Align with accessibility guidelines and screen reader navigation.

## Acceptance criteria

- [x] UX research document evaluates ergonomic trade-offs between static top bar / sidebar navigation versus a floating corner burger menu
- [x] Prototype demonstrates collapsible floating navigation button providing quick access to all application screens
- [x] The design ensures non-interference with card content, reading measure widths, and touch/click affordances

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

As StudyFrog adds features (timetable, prompt library, python console, active recall modes), the top navbar and sidebar risk visual crowding. The user requested researching moving navigation items into a floating burger button to maximize distraction-free reading area while retaining rapid screen switching.

### Design Notes

- Touchpoints: `docs/research/`, `crates/studyfrog-ui/src/view/`.
- Guardrails: P1 (no inherent `impl` blocks) and P2 (≤ 250 lines per `.rs` file).

### Dependencies

- EPIC-047 (Brand mascot icon and consolidated navigation UX).

### Open Questions

- None.
