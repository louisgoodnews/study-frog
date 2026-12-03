# `apply_rating_calibrated`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/schedule.rs:73`
- **Visibility:** `pub`

## Purpose

Like [`apply_rating`], but the starting difficulty of a first review is calibrated: the scheduler's
prior is blended with the difficulties of the user's earlier first answers (`observed`). With no
observations the prior is used unchanged.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
