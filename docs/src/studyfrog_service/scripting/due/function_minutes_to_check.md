# `minutes_to_check`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/scripting/due.rs:22`
- **Visibility:** `pub`

## Purpose

The minutes to check at `now_ms`: every minute after the last one checked, up to now (at most
[`MAX_CATCH_UP_MINUTES`]); just the current minute on the first tick; none when the clock went back.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
