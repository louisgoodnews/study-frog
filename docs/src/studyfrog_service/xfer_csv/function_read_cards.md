# `read_cards`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_csv.rs:96`
- **Visibility:** `pub`

## Purpose

Read CSV or TSV bytes after dropping the comment lines before the header: a model writes one `#` line
that names itself, and the file is read as if that line were not there.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
