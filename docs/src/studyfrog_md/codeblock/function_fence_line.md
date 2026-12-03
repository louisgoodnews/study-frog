# `fence_line`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/codeblock.rs:8`
- **Visibility:** private

## Purpose

Marker byte and run length when `line` is a fence line (up to 3 spaces of indent, then 3+ of
the same marker). Returns the rest of the line after the run.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
