# `apply_rating_sm2`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/schedule.rs:114`
- **Visibility:** `pub`

## Purpose

SM-2: the review record and new state. `prev` is the stored SM-2 state, `None` for the first
SM-2 review. Intervals are capped at `maximum_interval_days`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
