# `velocity_curve`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/cognitive_curves.rs:23`
- **Visibility:** `pub`

## Purpose

The learning velocity over study time: after each timed answer, the passing answers per minute of
answering so far. Points are (cumulative answering minutes, passing answers per minute), so the
last point is the profile's velocity figure and the curve shows whether it is rising.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
