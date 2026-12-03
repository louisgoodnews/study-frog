# `write_refs`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/refs_index.rs:12`
- **Visibility:** `pub(crate)`

## Purpose

Remember what the item's `referenced_by` says. An id that is a valid ULID is stored in its canonical form, any
other text as written (it will not match a stack, which the vault check reports). Stacks reference nothing.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
