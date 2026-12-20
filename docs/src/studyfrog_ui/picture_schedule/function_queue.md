# `queue`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_schedule.rs:32`
- **Visibility:** `pub`

## Purpose

Mark `uri` as queued. `true` when it was not queued before, so the caller submits the decode; a picture
that is already queued is never submitted twice.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
