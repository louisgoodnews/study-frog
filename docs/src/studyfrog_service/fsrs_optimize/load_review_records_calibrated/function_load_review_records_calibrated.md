# `load_review_records_calibrated`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/fsrs_optimize.rs:147`
- **Visibility:** `pub`

## Purpose

Load historical reviews from SQLite and convert them into FSRS optimization samples using custom
params. With `calibrated`, each item's first state starts from the calibrated prior (STORY-0177).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
