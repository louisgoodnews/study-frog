# `lock`

- **Kind:** function
- **Crate:** `studyfrog_log`
- **Source:** `src/state.rs:46`
- **Visibility:** `pub(crate)`

## Purpose

Locks a mutex. A poisoned lock is used anyway: a log must keep working after a panic elsewhere.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
