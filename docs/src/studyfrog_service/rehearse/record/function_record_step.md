# `record_step`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/rehearse/record.rs:23`
- **Visibility:** `pub`

## Purpose

Persist one engine step in a single transaction: events, lifecycle state, and (for
`UpdateSchedule` plans) a review plus new schedule state per rating, through each item's own
scheduler. `now` is the wall-clock time of the step.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
