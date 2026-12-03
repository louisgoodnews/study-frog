# `semantic_trend`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/cognitive_curves.rs:49`
- **Visibility:** `pub`

## Purpose

The running mean of the semantic scores, in time order. Points are (number of scored answers so
far, mean score in `[0, 1]`). Answers without a score are left out.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
