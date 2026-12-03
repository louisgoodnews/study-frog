# `find_duplicate_ids`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/validate.rs:9`
- **Visibility:** `pub`

## Purpose

Ids used by more than one entry, with every key that uses them, sorted by id.
Keys are typically file paths, so each offending file can be reported.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
