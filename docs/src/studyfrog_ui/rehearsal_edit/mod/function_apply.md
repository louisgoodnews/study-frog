# `apply`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/rehearsal_edit/mod.rs:32`
- **Visibility:** private

## Purpose

Applies a rehearsal edit message to the state and returns its effects. `Open` never reaches here:
[`update`] handles it, because it pauses the run first.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
