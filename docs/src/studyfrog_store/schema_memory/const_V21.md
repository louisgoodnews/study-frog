# `V21`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_memory.rs:6`
- **Visibility:** `pub(crate)`

## Purpose

Reviews, FSRS state and SM-2 state are kept for each (item, stack). Every row that exists becomes the row of the
item's primary stack (the stack whose folder holds it), or of the Inbox (uid 0) for a loose item or an item the
index does not know. Nothing is lost: each old row becomes exactly one new row.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
