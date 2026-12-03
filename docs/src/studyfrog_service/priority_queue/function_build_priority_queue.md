# `build_priority_queue`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/priority_queue.rs:83`
- **Visibility:** `pub`

## Purpose

Builds a priority-ordered queue of item Uids sliced to `budget`.

Filters candidates that are due or new, sorts descending by effective priority score,
and slices to `budget` items.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
