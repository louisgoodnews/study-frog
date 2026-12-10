# `spanning_frame`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/kit_card.rs:121`
- **Visibility:** `pub`

## Purpose

A frame as wide as the row it is drawn in, so a panel spans the whole width whatever its content is (TASK-0323).
The frame's outer rect is the row's width, and `add` lays out the content inside it. Use it for any panel that
must span the row, instead of a second copy of the frame code.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
