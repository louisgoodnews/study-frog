# `next_key`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/item_key.rs:59`
- **Visibility:** `pub`

## Purpose

The next free key of a prefix after the highest number among `taken` and `counter` (the
highest number ever handed out, so a deleted item's key is not given again).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
