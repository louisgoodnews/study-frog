# `draw_image`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/image.rs:78`
- **Visibility:** `pub`

## Purpose

The picture at `path` (relative to the vault), or its description when it cannot be shown. egui's
own image widget prints a warning sign when loading fails, and the bundled fonts have no glyph for
it, so the loading is handled here.

## Returns

The response of the widget drawn: the picture when it is shown (it senses clicks, so a context menu can be
attached), or the placeholder text otherwise.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
