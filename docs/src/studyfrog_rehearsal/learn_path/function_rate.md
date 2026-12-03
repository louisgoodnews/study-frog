# `rate`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/learn_path.rs:74`
- **Visibility:** `pub`

## Purpose

Walk `item` through the graph for its rating. The item comes back after `gap(rating)` other items when the walk
ends at a rate node; it leaves the run when the graph sends it out (a stop, a loop at its cap, or no way on).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
