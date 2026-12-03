# `candidates`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/queue.rs:50`
- **Visibility:** `pub`

## Purpose

Queue candidates from the indexed items and their schedules in the stacks the run covers. An item held by
several of them is one candidate, due when it is due in any, counted against the stack that makes it due.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
