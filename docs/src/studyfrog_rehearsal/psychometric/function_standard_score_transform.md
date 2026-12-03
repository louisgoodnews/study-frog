# `standard_score_transform`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/psychometric.rs:26`
- **Visibility:** `pub`

## Purpose

Convert a raw score to a standard score with the given target mean and standard deviation, for
example `T = 50 + 10z` or `IQ = 100 + 15z`. `sd` must be positive, otherwise `NaN`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
