# `oklch_to_rgb`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/color_science/rest.rs:40`
- **Visibility:** `pub`

## Purpose

An OKLCH colour in sRGB. A colour outside sRGB keeps its lightness and hue and loses chroma until it fits
(the gamut mapping CSS Color 4 describes, without its just-noticeable-difference shortcut).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
