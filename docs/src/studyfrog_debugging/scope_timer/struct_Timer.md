# `Timer`

- **Kind:** struct
- **Crate:** `studyfrog_debugging`
- **Source:** `src/scope_timer.rs:10`
- **Visibility:** `pub`

## Purpose

A timer that logs its elapsed time at debug level, with the field `elapsed_us`, when it is
dropped. Bind it to a named variable (`let _timer = ...`); `let _ = ...` drops it at once.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
