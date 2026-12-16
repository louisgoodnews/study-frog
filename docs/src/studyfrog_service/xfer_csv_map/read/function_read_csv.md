# `read_csv`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_csv_map/read.rs:17`
- **Visibility:** `pub`

## Purpose

Read a CSV or TSV file with the options; whatever is not chosen is detected. `Err` only when no reading is
possible at all (an empty file, or fewer than two columns).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
