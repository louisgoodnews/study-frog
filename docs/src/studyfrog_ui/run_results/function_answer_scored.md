# `answer_scored`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_results.rs:28`
- **Visibility:** `pub`

## Purpose

Keep the score if it is for the item now on screen; a late answer for an item already rated is
dropped. A failure is reported but never blocks rating: the user can always rate by hand.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
