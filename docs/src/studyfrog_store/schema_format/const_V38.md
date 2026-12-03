# `V38`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_format.rs:5`
- **Visibility:** `pub(crate)`

## Purpose

Rebuilds `run` (a CHECK cannot change in place; no table or view refers to it, as in V25 and V27) so its
mode may be `match`, and adds `filter_cloze`. Every row is kept; old rows get `filter_cloze = 0`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
