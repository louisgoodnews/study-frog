# `draw_image`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/image.rs:24`
- **Visibility:** `pub`

## Purpose

The picture at `path` (relative to the vault), or its description when it cannot be shown. egui's
own image widget prints a warning sign when loading fails, and the bundled fonts have no glyph for
it, so the loading is handled here.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
