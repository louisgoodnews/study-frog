# `apply_inline_sync`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/inline_sync_apply.rs:101`
- **Visibility:** `pub`

## Purpose

Create the new items and update the changed ones, then reindex once. `ids` gives one id per new
item (the random bytes of each are varied by its position).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
