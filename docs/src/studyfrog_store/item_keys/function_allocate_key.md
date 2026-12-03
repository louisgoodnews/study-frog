# `allocate_key`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/item_keys.rs:30`
- **Visibility:** `pub`

## Purpose

Hand out the next key for an item of `kind` (`stack`, `note`, `card` or `question`): one more than
the highest number in the index or ever handed out, which is remembered. `None` for other kinds.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
