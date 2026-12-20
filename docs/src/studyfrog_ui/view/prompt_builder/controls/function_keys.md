# `keys`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/prompt_builder/controls.rs:31`
- **Visibility:** `pub`

## Purpose

Reads the keys: Delete removes the selection, Ctrl+Z undoes the last change. Nothing is read while a text field has
focus, so typing in the palette is not taken as a command.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
