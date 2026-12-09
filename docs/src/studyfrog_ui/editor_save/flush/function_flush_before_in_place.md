# `flush_before_in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/editor_save/flush.rs:11`
- **Visibility:** `pub(crate)`

## Purpose

Saves unsaved edits, queuing `then` to run after the save. `None` means nothing was pending.
On a conflict it shows an error notice, queues nothing and returns no effects.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
