# `search_items`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/items/rows.rs:39`
- **Visibility:** `pub`

## Purpose

Items whose title contains `query` (case-insensitive; `%` and `_` taken literally) or whose key it is
(`flashcard_7`); that item first, then titles starting with it; at most `limit`, none for an empty query.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
