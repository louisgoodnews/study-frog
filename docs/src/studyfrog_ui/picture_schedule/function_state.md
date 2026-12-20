# `state`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_schedule.rs:21`
- **Visibility:** `pub`

## Purpose

The state of the picture at an address. `cached` is what the cache holds for it: `Some(true)` for a
texture, `Some(false)` for a miss, `None` for nothing. `pending` holds the addresses queued on the worker.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
