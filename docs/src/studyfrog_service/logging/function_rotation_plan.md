# `rotation_plan`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/logging.rs:83`
- **Visibility:** `pub`

## Purpose

The renames that make room for a fresh file, oldest first (`log.1` to `log.2`, then `log` to
`log.1`). With `kept` files the oldest copy is overwritten. At least two files are kept.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
