# `backtest`

- **Kind:** function
- **Crate:** `studyfrog_report`
- **Source:** `src/backtest.rs:108`
- **Visibility:** `pub`

## Purpose

Forecast the `horizon` days after `cut` from the history up to `cut`, and compare with the reviews
that really happened on those days. `None` without any history before `cut` or any review after it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
