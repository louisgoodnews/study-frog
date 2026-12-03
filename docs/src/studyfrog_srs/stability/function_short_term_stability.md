# `short_term_stability`

- **Kind:** function
- **Crate:** `studyfrog_srs`
- **Source:** `src/stability.rs:17`
- **Visibility:** `pub`

## Purpose

Same-day review (less than one day since the last): `S * e^(w17 (G - 3 + w18)) * S^-w19`.
Recall ratings never shrink stability here.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
