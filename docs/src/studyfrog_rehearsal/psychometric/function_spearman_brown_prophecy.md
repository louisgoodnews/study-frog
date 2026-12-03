# `spearman_brown_prophecy`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/psychometric.rs:41`
- **Visibility:** `pub`

## Purpose

The Spearman-Brown prophecy: the reliability of a test lengthened by factor `k`.
`k * r / (1 + (k - 1) * r)`. `k` must be positive, otherwise `NaN`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
