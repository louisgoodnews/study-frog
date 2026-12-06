# `detect_header`

- **Kind:** function
- **Crate:** `studyfrog_ext_example`
- **Source:** `src/delimited/header.rs:17`
- **Visibility:** `pub(super)`

## Purpose

Map a first row to its columns when it is a header. Returns `None` for a headerless row, and
an error when the row names a prompt-style column but has no front and back.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
