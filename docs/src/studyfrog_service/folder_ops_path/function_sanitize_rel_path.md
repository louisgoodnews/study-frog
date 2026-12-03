# `sanitize_rel_path`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/folder_ops_path.rs:39`
- **Visibility:** `pub`

## Purpose

Validate a relative vault path: must not be empty, absolute, contain drive letters,
escape root (`..`), use forbidden chars or device names, or access `.studyfrog`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
