# `decode`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_load.rs:28`
- **Visibility:** private

## Purpose

Decode the picture at `file` scaled to the size rule. `None` when it cannot be read, is not a picture,
or its header declares more pixels than the budget allows; a refused picture is never decoded.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
