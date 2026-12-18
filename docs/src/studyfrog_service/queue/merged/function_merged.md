# `merged`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/queue.rs:28`
- **Visibility:** private

## Purpose

The schedule a run sees for an item, from the selected stacks that hold it: the earliest due date among them,
and none (a new item) when any of them has never scheduled it. Also the stack that schedule belongs to.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
