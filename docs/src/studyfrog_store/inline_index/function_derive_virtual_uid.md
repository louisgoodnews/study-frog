# `derive_virtual_uid`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/inline_index.rs:33`
- **Visibility:** `pub`

## Purpose

Derives a deterministic 128-bit UID for a virtual card from parent UID, line number, and term.

Ensures edits to the definition on the same line keep a stable identity.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
