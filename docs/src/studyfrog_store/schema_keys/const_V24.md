# `V24`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_keys.rs:6`
- **Visibility:** `pub(crate)`

## Purpose

`item.key` and `item.color` mirror the `key` and `color` of each file's front matter (derived, so
every file is read again once). `key_counter` remembers the highest number handed out per prefix,
so a key of a deleted item is never handed out again; it is authoritative, not derived.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
