# `standard_error_of_measurement`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/psychometric.rs:6`
- **Visibility:** `pub`

## Purpose

Standard error of measurement: `s_x * sqrt(1 - r_xx)`. `s_x` is the test's standard deviation and
`r_xx` its reliability. Reliability outside `[0, 1]` gives `NaN`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
