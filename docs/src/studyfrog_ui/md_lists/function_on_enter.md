# `on_enter`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/md_lists.rs:91`
- **Visibility:** `pub`

## Purpose

Enter with the cursor at `at`: `Some` when the line is a list item and the list is to be continued or ended,
`None` when the editor's own line break is right (not a list, or the cursor sits inside the marker).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
