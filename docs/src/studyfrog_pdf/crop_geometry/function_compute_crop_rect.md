# `compute_crop_rect`

- **Kind:** function
- **Crate:** `studyfrog_pdf`
- **Source:** `src/crop_geometry.rs:8`
- **Visibility:** `pub`

## Purpose

Computes a rectangular bounding box from drag start and current positions clamped to page bounds.

Ensures minimum/maximum ordering and returns `(x, y, width, height)`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
