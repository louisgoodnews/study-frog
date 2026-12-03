# `estimate_model`

- **Kind:** function
- **Crate:** `studyfrog_report`
- **Source:** `src/backtest.rs:56`
- **Visibility:** `pub`

## Purpose

Estimate how reviews unfold from the history up to `cut`: how fast intervals grow, how often
reviews lapse, how long the first gap is, and how many new items start per day (last 14 days).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
