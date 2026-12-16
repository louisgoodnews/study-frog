# `touch_latched`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_touch/gesture.rs:100`
- **Visibility:** `pub(crate)`

## Purpose

Whether a finger is on the page this frame or was dragging it last frame and lets go now.
The release frame of a finger pan must not select words, so the flag is kept until then.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
