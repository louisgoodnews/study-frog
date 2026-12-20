# `rated_step_hinted`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/hint_step.rs:9`
- **Visibility:** `pub`

## Purpose

True when the hint of the item was opened in the step of its last rating: after the last `ItemShown` of the item before
that rating, and before the rating itself. False when the item was never rated. A hint opened in an earlier step of a
requeued item does not count, because the later rating was not lowered (DEC-0056).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
