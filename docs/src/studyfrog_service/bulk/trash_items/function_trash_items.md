# `trash_items`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/bulk/trash_items.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Moves each item into the trash, then re-reads the index once. The items that cannot be moved are listed with the reason, and the rest are done.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
