# `undo`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/prompt_edit/undo.rs:57`
- **Visibility:** `pub`

## Purpose

Undoes the last recorded change: the graph and the spots come back, and the selection, the error and the notice are
cleared. Nothing is recorded. With an empty history the model is returned unchanged.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
