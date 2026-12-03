# `save_canvas`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/canvas/exec.rs:51`
- **Visibility:** `pub`

## Purpose

Write the canvas of `stack` as an edit: atomically, and only over a file that parses (or no file). `label`
names the change for the undo list; `now_ms` is the time of the change.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
