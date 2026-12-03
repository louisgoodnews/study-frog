# `StoredNotification`

- **Kind:** struct
- **Crate:** `studyfrog_store`
- **Source:** `src/notifications.rs:10`
- **Visibility:** `pub`

## Purpose

One stored notification. `kind` is `info` or `error`; `target` is free text the app understands
(`screen:calendar`, `item:<id>`), `None` when there is nothing to open.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
