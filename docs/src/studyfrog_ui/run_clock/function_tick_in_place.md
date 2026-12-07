# `tick_in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_clock.rs:81`
- **Visibility:** `pub`

## Purpose

End a countdown whose time is up: the engine finishes the run on a tick at or after the limit. The state
changes in place; the run's own update still takes the state by value, so it is moved out and back here.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
