# `export_bundle`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_export/bundle.rs:4`
- **Visibility:** `pub`

## Purpose

The bundle of the whole library (`scope` `None`) or of the stack at `scope` with the stacks inside it.

## Notes

A stack's bundle also carries the pictures its items reference in `assets/` (`add_referenced_pictures`,
EPIC-093), which the stack's own folder does not hold.

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
