# `rename_pdf`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/pdf_library.rs:109`
- **Visibility:** `pub`

## Purpose

Give a PDF a new file name (same folder). Its notes file moves with it and every note, card or link that
names the old path is rewritten. Returns the new path and the number of files that were rewritten.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
