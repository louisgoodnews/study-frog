# `split_blocks`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/fence.rs:64`
- **Visibility:** `pub`

## Purpose

Split the YAML region into top-level key blocks. Comments, blank lines and indented or
`- ` lines belong to the preceding key. Leading text before the first key is dropped.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
