# `index_pdfs`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/pdfs.rs:94`
- **Visibility:** `pub`

## Purpose

Make the PDF index match the files on disk, at most [`FILES_PER_PASS`] files at a time.
`true` when anything in the index changed. Files modified moments ago are left for the next pass.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
