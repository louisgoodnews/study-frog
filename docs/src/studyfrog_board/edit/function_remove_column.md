# `remove_column`

- **Kind:** function
- **Crate:** `studyfrog_board`
- **Source:** `src/edit.rs:89`
- **Visibility:** `pub`

## Purpose

Remove a column. Its cards go to the end of the previous column (the next one when it was first).
That may leave the receiving column over its limit. The last column cannot be removed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
