# `opened_model`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/exec_pdf/recognise.rs:17`
- **Visibility:** private

## Purpose

Opens the approved model from the models folder, or says why it cannot: no folder is known, or the host has no recogniser. The opener itself refuses a missing file or an unapproved hash, and keeps the verified record (DEC-0103).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
