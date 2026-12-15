# `abort_unfinished_runs`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/runs/state.rs:35`
- **Visibility:** `pub`

## Purpose

Crash recovery: every run still idle, running or paused becomes aborted and its log is closed
with a `run_aborted` event. Returns how many runs were recovered.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
