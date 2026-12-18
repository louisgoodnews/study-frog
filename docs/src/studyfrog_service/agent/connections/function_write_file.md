# `write_file`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/agent/connections.rs:44`
- **Visibility:** `pub(super)`

## Purpose

Writes `text` to `dir/file` through a temporary file and a rename, creating `dir` first; `private` makes the file owner-only before it is renamed into place.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
