# `trash_unindexed`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/trash_move.rs:33`
- **Visibility:** `pub`

## Purpose

Moves `target` into the trash as [`trash_path`] does, but leaves the index to the caller, so a bulk delete re-reads the index once instead of once per item.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
