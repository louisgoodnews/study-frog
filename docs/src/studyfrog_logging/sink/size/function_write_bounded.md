# `write_bounded`

- **Kind:** function
- **Crate:** `studyfrog_logging`
- **Source:** `src/sink/size.rs:93`
- **Visibility:** private

## Purpose

Writes `buf` into the current file, first starting a new one when this write would pass the limit.
A file that is still empty takes the write even when it is larger than the limit.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
