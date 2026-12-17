# `reviews_to_records_calibrated`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/fsrs_optimize.rs:96`
- **Visibility:** `pub`

## Purpose

Like [`reviews_to_records`], but the first state starts from the calibrated prior: its difficulty
is blended with `observed` (see `schedule::calibrated_initial`). With no observations it is the same.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
