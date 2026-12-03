# `Timer`

- **Kind:** struct
- **Crate:** `studyfrog_debug`
- **Source:** `src/timer.rs:9`
- **Visibility:** `pub`

## Purpose

A timer that logs its elapsed time at Debug level when it is dropped, with the field
`elapsed_us`. Bind it to a named variable (`let _timer = ...`); `let _ = ...` drops it at once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
