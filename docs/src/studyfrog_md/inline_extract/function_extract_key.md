# `extract_key`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/inline_extract.rs:112`
- **Visibility:** `pub`

## Purpose

A stable key of a block (its kind and its front with case and spacing evened out), so a later
sync finds the item it made: 16 hex digits of FNV-1a. Changing the definition keeps the key.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
