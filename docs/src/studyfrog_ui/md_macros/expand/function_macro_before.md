# `macro_before`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/md_macros/expand.rs:8`
- **Visibility:** `pub`

## Purpose

The macro that ends at `caret` (in characters) with a closing brace, with the range it covers (start, end in
characters) and what it writes. `None` when the text before the caret is not a complete, known macro.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
