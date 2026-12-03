# `V20`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_refs.rs:6`
- **Visibility:** `pub(crate)`

## Purpose

`item_ref` holds what the files say (`referenced_by`, even when it is wrong, so the vault check can report it);
the view `membership` is the truth the services read: an item belongs to its primary stack (the stack whose
folder holds it) and to every existing stack that references it. Every file is read again once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
