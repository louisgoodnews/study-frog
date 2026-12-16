# `merge_rows`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_csv_map/repair.rs:26`
- **Visibility:** `pub(super)`

## Purpose

Joins continuation rows onto the row before them, with a line break, when the row before is short or the
continuation has too few cells: an unquoted line break inside a field of a headed comma file.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
