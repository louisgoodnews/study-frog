# `next_interval`

- **Kind:** function
- **Crate:** `studyfrog_srs`
- **Source:** `src/sm2.rs:44`
- **Visibility:** private

## Purpose

Interval in days for the review after `repetitions` passes: 1 day, then 6 days, then the
previous interval times the ease, rounded up.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
