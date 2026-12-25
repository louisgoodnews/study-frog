# `clean_stem`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit_vault.rs:68`
- **Visibility:** private

## Purpose

Strips a trailing `-xxxxxxxx` content hash and any trailing `-edited` or `-marked` suffixes so
repeated edits produce `<stem>-edited-<hash>.<ext>` or `<stem>-marked-<hash>.<ext>`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
