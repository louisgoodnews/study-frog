# `fit_of`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/ollama/fit.rs:41`
- **Visibility:** `pub`

## Purpose

Whether a model needing `need` bytes fits: in video memory when that is known and enough, else in
free memory. An unknown need is `Unknown`; so is an unknown free memory when video memory does not
hold the model either.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
