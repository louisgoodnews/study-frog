# `tick_memory_timer`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/memory/timer.rs:11`
- **Visibility:** `pub`

## Purpose

Advance the clock to `now_ms`: hide a mismatch whose delay has passed, and end the session when
the time limit is reached. Time never runs backwards, and a finished session's clock stops: its
time is the time it ended at. A timeout turns the unmatched cards face up.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
