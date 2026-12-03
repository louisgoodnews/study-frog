# `save_ink`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/pdf_ink.rs:53`
- **Visibility:** `pub`

## Purpose

Write the strokes of a PDF atomically (temp file, then rename), or remove its ink file when no stroke
is left. `pages` is the page count of the PDF.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
