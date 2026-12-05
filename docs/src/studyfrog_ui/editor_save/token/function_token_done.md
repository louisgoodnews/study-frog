# `token_done`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/editor_save.rs:23`
- **Visibility:** `pub`

## Purpose

True when typing turned `old` into `new` and the last character put in is a whitespace or a line break, so a
token (a word) is finished. A deletion never finishes one.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
