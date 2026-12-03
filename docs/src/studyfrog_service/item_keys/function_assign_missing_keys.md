# `assign_missing_keys`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/item_keys.rs:73`
- **Visibility:** `pub`

## Purpose

Give every stack and item without a key the next key of its kind, oldest first, and reindex once.
Files that cannot be changed are listed and left alone; the snapshot puts every change back.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
