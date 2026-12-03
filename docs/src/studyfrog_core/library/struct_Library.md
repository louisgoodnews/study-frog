# `Library`

- **Kind:** struct
- **Crate:** `studyfrog_core`
- **Source:** `src/library.rs:10`
- **Visibility:** `pub`

## Purpose

All loaded content. Kinds are stored separately so scans over one kind (for example due cards)
touch contiguous memory and never branch on a tag.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
