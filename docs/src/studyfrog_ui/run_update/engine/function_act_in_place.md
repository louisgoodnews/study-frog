# `act_in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_update/engine.rs:19`
- **Visibility:** `pub(crate)`

## Purpose

Feed one action to the engine, in place. Actions the engine refuses (a rating before the answer is
revealed, a second flip, ...) are ignored: they are stray key presses, not errors.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
