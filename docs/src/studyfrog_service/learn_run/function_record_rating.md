# `record_rating`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/learn_run.rs:79`
- **Visibility:** `pub`

## Purpose

Walk the graph of custom run `run` for `item` after it was rated `rating`, and store the steps taken. Does
nothing for a built-in run. Called inside the transaction that stores the rating.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
