# `flush_before`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/editor_save.rs:162`
- **Visibility:** `pub`

## Purpose

Before leaving: when there is something unsaved or a save is running, save and then replay `then`.
`None` means there is nothing to wait for and the state is untouched; `Some` is the work to wait for.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
