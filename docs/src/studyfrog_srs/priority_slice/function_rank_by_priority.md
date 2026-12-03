# `rank_by_priority`

- **Kind:** function
- **Crate:** `studyfrog_srs`
- **Source:** `src/priority_slice.rs:81`
- **Visibility:** `pub`

## Purpose

Sorts a slice of items in descending order of their effective priority score.

Items with higher priority scores appear first in the slice.
Ties preserve their relative order (stable sort).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
