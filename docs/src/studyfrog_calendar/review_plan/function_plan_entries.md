# `plan_entries`

- **Kind:** function
- **Crate:** `studyfrog_calendar`
- **Source:** `src/review_plan.rs:39`
- **Visibility:** `pub`

## Purpose

The entries from `from_day` to `to_day` (both included), by day and then stack. An item that is already
overdue appears on `from_day`; items that are done or paused, or in a stack that is, appear nowhere.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
