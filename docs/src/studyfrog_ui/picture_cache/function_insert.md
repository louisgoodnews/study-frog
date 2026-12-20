# `insert`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_cache.rs:35`
- **Visibility:** `pub`

## Purpose

Hold `value` for `key` as the most recently used, then drop the least recently used pictures until the
cache is within [`CACHE_BUDGET_BYTES`]. The newest picture is never dropped, even when it alone is over
the budget, so a picture on screen is never removed by the one that follows it. The values dropped are
returned, so the caller can drop them outside any lock: a texture handle calls back into its context.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
