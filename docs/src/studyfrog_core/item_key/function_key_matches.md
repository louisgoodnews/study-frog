# `key_matches`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/item_key.rs:86`
- **Visibility:** `pub`

## Purpose

Whether an item's key satisfies `key op typed` in a query: case-insensitive, `NOTE_012` is
`NOTE_12`; an item without a key matches only `!=` and `!~`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
