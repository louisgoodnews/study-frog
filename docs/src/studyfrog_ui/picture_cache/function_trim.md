# `trim`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_cache.rs:54`
- **Visibility:** private

## Purpose

Drop from the least recently used end until the cache holds at most `budget` bytes, keeping the newest
entry. Returns the values dropped, oldest first.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
