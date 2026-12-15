# `sort_key`

- **Kind:** function
- **Crate:** `studyfrog_report`
- **Source:** `src/familiarity/events.rs:14`
- **Visibility:** `pub(super)`

## Purpose

A total order for events: by time, then by kind and size, so that events at the same instant give the same
result whatever order they were stored in.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
