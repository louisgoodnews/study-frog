# `drag_area`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/crop_view.rs:60`
- **Visibility:** `pub`

## Purpose

Makes the shown picture a drag area: the drag start is kept in the frame memory, and each frame of the
drag reports the rectangle it makes (`None` while it is too small). The current rectangle is drawn.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
