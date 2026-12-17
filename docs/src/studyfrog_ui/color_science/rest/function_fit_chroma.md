# `fit_chroma`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/color_science/rest.rs:10`
- **Visibility:** `pub`

## Purpose

The largest chroma up to `limit` that sRGB can show at this lightness and hue. The gamut's slice is not convex
near its corners, so it steps down from `limit` until the colour fits, then bisects the last step (to 1e-5).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
