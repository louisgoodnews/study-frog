# `store`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_load.rs:115`
- **Visibility:** private

## Purpose

Upload a finished decode and keep it in the cache: a texture when it has pixels, a miss when it has none.
The entries the cache drops are released after the context lock is free, since a texture frees itself
through the context.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
