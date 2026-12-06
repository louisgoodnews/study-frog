# `calibrate`

- **Kind:** function
- **Crate:** `studyfrog_slm`
- **Source:** `src/score/calibrate.rs:5`
- **Visibility:** `pub`

## Purpose

Stretch a cosine similarity so that `pivot` becomes 0.7, 0 stays 0 and 1 stays 1 (two straight
pieces). Monotone, so the order of answers never changes.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
