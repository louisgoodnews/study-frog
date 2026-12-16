# `observe`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_touch/touch_layout.rs:15`
- **Visibility:** `pub`

## Purpose

Record this frame's touches. `remembered` is the saved `touch_seen`: when set, the layout is on
before any touch. Returns `true` only on the frame a touch first turns it on, so it is stored once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
