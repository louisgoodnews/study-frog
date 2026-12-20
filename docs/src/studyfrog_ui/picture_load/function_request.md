# `request`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_load.rs:88`
- **Visibility:** private

## Purpose

Queue the decode of the picture at `file` under `uri`, unless it is already queued. A worker that is gone
makes the picture a miss at once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
