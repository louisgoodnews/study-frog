# `tick_in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/editor_save.rs:101`
- **Visibility:** `pub`

## Purpose

The once-a-second check for the 5 second limit and for the retry of a failed save. Saves when the unsaved
edit is older than `SAVE_AFTER_MS`, no save is running and there is no conflict.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
