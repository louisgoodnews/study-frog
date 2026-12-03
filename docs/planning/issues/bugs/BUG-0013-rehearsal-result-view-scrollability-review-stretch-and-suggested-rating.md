---
id: BUG-0013
type: bug
title: "Rehearsal result view scrollability, stretched review area, and suggested rating visibility"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-031
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m11, rehearsal, ui]
estimate: 2
created: 2026-11-05
updated: 2026-11-13
---

# BUG-0013: Rehearsal result view scrollability, stretched review area, and suggested rating visibility

## Observed behaviour

On the rehearsal result screen ("Run finished"), the overall view was not scrollable, the "Review" area was restricted to `max_height(140.0)` (showing barely two items at a time), and "Suggested rating" appeared to be missing whenever `row.suggestion` was `None`.

Root cause:
1. `crates/studyfrog-ui/src/view/summary.rs` rendered all summary widgets directly without an outer `egui::ScrollArea::vertical()`, and hardcoded `.max_height(140.0)` on the Review `ScrollArea`.
2. `crates/studyfrog-ui/src/view/summary_items.rs` only rendered `"Suggested rating: ..."` and the reading speed metrics (`"{words} words in {s} s"`) inside `if let (Some(s), Some(rated)) = (row.suggestion, row.rated)`, leaving items without an override suggestion with no `Suggested rating:` label at all.

## Expected behaviour

- [x] The entire rehearsal result (summary) view is wrapped in an outer vertical ScrollArea so all sections remain accessible on any window height
- [x] The Review section stretches dynamically in height with its own inner vertical ScrollArea instead of being capped at 140px
- [x] Every review item card displays a Suggested rating value (along with reading word count and time when available) even when no rating change is needed

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

- Wrap `summary::draw` in an outer `egui::ScrollArea::vertical().id_salt("summary-outer-scroll").auto_shrink([false, false])`.
- Compute the inner Review `ScrollArea` height dynamically from `ui.available_height()` (stretching to fill available vertical space while keeping a generous minimum height) with `.id_salt("summary-review-scroll")`.
- In `summary_items::card`, always show `"Suggested rating: ..."` (showing the suggested override rating when `row.suggestion` is `Some`, or the confirmed/current rating when no change is suggested) and display reading word count/time when available.
