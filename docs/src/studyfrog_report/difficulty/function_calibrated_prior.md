# `calibrated_prior`

- **Kind:** function
- **Crate:** `studyfrog_report`
- **Source:** `src/difficulty.rs:62`
- **Visibility:** `pub`

## Purpose

Blend a prior difficulty with observed difficulties. The prior counts as [`PRIOR_WEIGHT`]
observations, so a few answers move it a little and many answers move it a lot.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
