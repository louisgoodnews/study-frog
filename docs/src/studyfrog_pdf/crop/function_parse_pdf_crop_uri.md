# `parse_pdf_crop_uri`

- **Kind:** function
- **Crate:** `studyfrog_pdf`
- **Source:** `src/crop.rs:54`
- **Visibility:** `pub`

## Purpose

Parses a PDF crop URI into a `PdfCropAnchor`.

Supports URI formats such as:
- `path/to/doc.pdf#page=84&bbox=150.0,220.0,500.0,480.0`
- `source: path/to/doc.pdf#page=84&bbox=150.0,220.0,500.0,480.0`
- With or without surrounding quotes.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
