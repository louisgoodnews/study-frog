# `normalize_row`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_csv_map/repair.rs:7`
- **Visibility:** `pub(super)`

## Purpose

Splits a comma row with more cells than the header back into front and back, at the first cell that ends
with a question mark, so unquoted commas inside the front or the back do not truncate them.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
