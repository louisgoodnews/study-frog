# `save_document`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/document.rs:60`
- **Visibility:** `pub`

## Purpose

Save `doc` over `path`. Refused with [`ServiceError::Conflict`] if the file no longer has the
content that was loaded (`expected_hash`), so edits made elsewhere are never overwritten. The
document's `updated` time is set to `now`. The write goes through a temporary file.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
