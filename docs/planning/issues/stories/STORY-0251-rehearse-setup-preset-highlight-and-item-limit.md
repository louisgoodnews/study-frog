---
id: STORY-0251
type: story
title: "Highlight active Rehearse setup preset and streamline run item-limit selection"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a158e1d0, 9164507a]
pull_requests: []
labels: [m14, ui, rehearse]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0251: Highlight active Rehearse setup preset and streamline run item-limit selection

## User story

Upgrade `crates/studyfrog-ui/src/view/setup_how.rs` and `crates/studyfrog-ui/src/setup/` so the active preset is highlighted and run item limits are easy to set and strictly enforced (`TASK-0315`).

## Acceptance criteria

- [x] The active Rehearse setup preset (`Spaced repetition`, `Everything, in order`, `Everything, shuffled`, `Hardest first`, `Not seen for longest`) is visually highlighted in Step 2 (`How`) whenever the current settings match that preset
- [x] Setting a maximum number of items for a run is clear, ergonomic (quick preset chips plus custom numeric input with validation), and reliably caps the preview count and actual run queue
- [x] Headless UI tests verify preset highlighting and run item-limit enforcement

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Reported by the user with a screenshot of **Rehearse -> Step 2 (`How do you want to rehearse?`)**:
1. The top preset buttons (`Spaced repetition`, `Everything, in order`, `Everything, shuffled`, `Hardest first`, `Not seen for longest`) use plain `ui.button(...)` rather than `selectable_label`, so none of them is highlighted to indicate the currently selected mode/preset.
2. Users want an intuitive, reliable way to cap the number of items included in a run (`Maximum number of items` with quick-pick chips and verified enforcement in the preview and queue).

### Design Notes

- Child task: `TASK-0315`

### Dependencies

- `EPIC-073`
