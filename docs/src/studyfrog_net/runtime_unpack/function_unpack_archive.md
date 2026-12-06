# `unpack_archive`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/runtime_unpack.rs:11`
- **Visibility:** `pub`

## Purpose

Unpacks `archive` into `dest`, removing the first path component of every entry (the archive's top folder).
The top folder itself is not written. Returns a sentence for the user on failure.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
