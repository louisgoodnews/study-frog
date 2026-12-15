# `id_in_use`

- **Kind:** function
- **Crate:** `studyfrog_board`
- **Source:** `src/edit.rs:9`
- **Visibility:** private

## Purpose

True when a column or a card on the board already has this id. Columns and cards share one
id space, so adds check both kinds before they insert.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
