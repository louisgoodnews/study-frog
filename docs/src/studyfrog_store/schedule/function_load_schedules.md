# `load_schedules`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/schedule.rs:185`
- **Visibility:** `pub`

## Purpose

Every scheduled item. `scheduler_of` says which algorithm an item uses now; when an item only has
state from the other algorithm (its stack was switched), that state's due date keeps it scheduled
until its next review creates fresh state in the new algorithm.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
