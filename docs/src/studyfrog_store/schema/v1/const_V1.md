# `V1`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema/v1.rs:5`
- **Visibility:** private

## Purpose

Derived index (rebuildable from the vault) followed by authoritative history. History tables
have no foreign keys to `item`, so deleting or renaming a file never deletes history.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
