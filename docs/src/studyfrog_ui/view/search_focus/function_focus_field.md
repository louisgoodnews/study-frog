# `focus_field`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/search_focus.rs:85`
- **Visibility:** `pub`

## Purpose

Give the field the keyboard when the shortcut was pressed or the protocol asked for it (`requested`),
selecting its `len` characters so the next key replaces the text. Call it with the field's response,
right after the field is drawn. Returns whether the field took the keyboard (then [`taken`] names it).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
