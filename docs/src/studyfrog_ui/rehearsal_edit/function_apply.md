# `apply`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/rehearsal_edit.rs:99`
- **Visibility:** private

## Purpose

Applies a rehearsal edit message to the state and returns its effects. `Open` never reaches here:
[`update`] handles it, because it pauses the run by value first.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
