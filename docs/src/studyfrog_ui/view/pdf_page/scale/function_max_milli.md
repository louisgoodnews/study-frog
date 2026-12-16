# `max_milli`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_page/scale.rs:15`
- **Visibility:** `pub`

## Purpose

The largest scale (thousandths, a multiple of 50) at which a page of `page` points fits into a
texture of `max_side` texels a side and into the renderer's pixel budget. Above it the page
is drawn at this scale and stretched, rather than failing to render or to upload.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
