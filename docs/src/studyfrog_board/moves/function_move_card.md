# `move_card`

- **Kind:** function
- **Crate:** `studyfrog_board`
- **Source:** `src/moves.rs:17`
- **Visibility:** `pub`

## Purpose

Move a card to column `to` at `index` (clamped to the end). Reordering inside a column is always
allowed. Entering another column is refused in `Strict` mode when it is full.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
